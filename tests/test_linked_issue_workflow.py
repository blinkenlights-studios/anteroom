"""Behavior tests for the linked-issue GitHub Actions job."""

from __future__ import annotations

import json
import os
import random
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github" / "workflows" / "linked-issue.yml"
REPOSITORY = "blinkenlights-studios/anteroom"
REPOSITORY_URL = f"https://api.github.com/repos/{REPOSITORY}"


def extract_job_script() -> str:
    """Return the executable run block from the linked-issue job."""
    lines = WORKFLOW.read_text(encoding="utf-8").splitlines()
    step_index = next(
        index
        for index, line in enumerate(lines)
        if line.strip() == "- name: Validate linked issue"
    )
    run_index = next(
        index
        for index in range(step_index + 1, len(lines))
        if lines[index].strip() == "run: |"
    )
    run_indent = len(lines[run_index]) - len(lines[run_index].lstrip())
    content_indent = next(
        len(line) - len(line.lstrip())
        for line in lines[run_index + 1 :]
        if line.strip()
    )

    script_lines: list[str] = []
    for line in lines[run_index + 1 :]:
        if line.strip() and len(line) - len(line.lstrip()) <= run_indent:
            break
        script_lines.append(line[content_indent:] if line.strip() else "")
    return "\n".join(script_lines).rstrip() + "\n"


class LinkedIssueWorkflowTests(unittest.TestCase):
    """Exercise the approved rule, including comment and code-example exclusions."""

    @classmethod
    def setUpClass(cls) -> None:
        missing = [name for name in ("bash", "jq", "python3") if shutil.which(name) is None]
        if missing:
            raise RuntimeError(f"The workflow test needs these tools: {', '.join(missing)}")
        cls.script = extract_job_script()

    def run_job(
        self,
        body: str,
        issues: dict[str, dict[str, object]] | None = None,
        author: str = "contributor",
        statuses: dict[str, int] | None = None,
    ) -> tuple[subprocess.CompletedProcess[str], list[str]]:
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_path = Path(temporary_directory)
            fixture_path = temporary_path / "issues.json"
            call_log_path = temporary_path / "calls.jsonl"
            fixture_path.write_text(
                json.dumps({"issues": issues or {}, "statuses": statuses or {}}),
                encoding="utf-8",
            )

            gh_path = temporary_path / "gh"
            gh_path.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, sys\n"
                "args = sys.argv[1:]\n"
                "if len(args) != 3 or args[:2] != ['api', '--include']:\n"
                "    raise SystemExit(2)\n"
                "endpoint = args[2]\n"
                "expected_prefix = 'repos/' + os.environ['GITHUB_REPOSITORY'] + '/issues/'\n"
                "if not endpoint.startswith(expected_prefix):\n"
                "    raise SystemExit(2)\n"
                "with open(os.environ['GH_CALL_LOG'], 'a', encoding='utf-8') as log:\n"
                "    log.write(endpoint + '\\n')\n"
                "number = endpoint.rsplit('/', 1)[1]\n"
                "with open(os.environ['GH_FIXTURES'], encoding='utf-8') as source:\n"
                "    fixtures = json.load(source)\n"
                "record = fixtures['issues'].get(number)\n"
                "status = fixtures['statuses'].get(number, 404 if record is None else 200)\n"
                "reason = {200: 'OK', 403: 'Forbidden', 404: 'Not Found', 503: 'Service Unavailable'}.get(status, 'Error')\n"
                "print(f'HTTP/2.0 {status} {reason}')\n"
                "print('content-type: application/json')\n"
                "print()\n"
                "print(json.dumps(record if status == 200 else {'message': reason}))\n"
                "if status != 200:\n"
                "    raise SystemExit(1)\n",
                encoding="utf-8",
            )
            gh_path.chmod(0o755)

            environment = os.environ.copy()
            environment.update(
                {
                    "GH_CALL_LOG": str(call_log_path),
                    "GH_FIXTURES": str(fixture_path),
                    "GH_TOKEN": "test-token",
                    "GITHUB_REPOSITORY": REPOSITORY,
                    "PR_AUTHOR": author,
                    "PR_BODY": body,
                    "PATH": str(temporary_path) + os.pathsep + environment["PATH"],
                }
            )
            result = subprocess.run(
                ["bash", "-e", "-u", "-o", "pipefail", "-c", self.script],
                cwd=ROOT,
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            calls = (
                call_log_path.read_text(encoding="utf-8").splitlines()
                if call_log_path.exists()
                else []
            )
            return result, calls

    @staticmethod
    def issue(state: str = "open", repository_url: str = REPOSITORY_URL) -> dict[str, object]:
        return {"state": state, "repository_url": repository_url}

    @staticmethod
    def pull_request() -> dict[str, object]:
        return {"state": "open", "repository_url": REPOSITORY_URL, "pull_request": {}}

    @classmethod
    def fixture_records(cls) -> dict[str, dict[str, object]]:
        return {
            "66": cls.issue(),
            "10": cls.pull_request(),
            "900000": cls.issue("closed"),
        }

    def test_open_issue_reference_passes_case_insensitively(self) -> None:
        result, calls = self.run_job("rEfS #66", {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_missing_reference_fails_without_an_api_request(self) -> None:
        result, calls = self.run_job("A description without an issue link")
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_prose_issue_mentions_are_not_directives(self) -> None:
        result, calls = self.run_job(
            "This contribution closes #66 in prose.", {"66": self.fixture_records()["66"]}
        )
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_html_comment_directives_are_ignored(self) -> None:
        body = "\n".join(("<!--", "Refs #66", "Closes #10", "-->"))
        result, calls = self.run_job(body, self.fixture_records())
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_inline_code_comment_marker_does_not_hide_a_directive(self) -> None:
        body = "The marker is `<!--`.\n\nRefs #66"
        result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_later_html_comment_hides_its_directive(self) -> None:
        body = "Description <!-- first --> <!--\nRefs #66\n-->"
        result, calls = self.run_job(body, self.fixture_records())
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_markdown_code_examples_are_ignored(self) -> None:
        body = "\n".join(
            (
                "```markdown",
                "Refs #66",
                "```",
                "",
                "    Closes #10",
                "",
                "An inline example says `Fixes #66`.",
                "`",
                "Refs #66",
                "`",
            )
        )
        result, calls = self.run_job(body, self.fixture_records())
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_unmatched_backtick_in_earlier_paragraph_does_not_hide_directive(self) -> None:
        body = "A literal ` character.\n\nRefs #66"
        result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_review_block_boundaries_end_backtick_lookahead(self) -> None:
        for indentation in range(4):
            for boundary in ("# Heading", "> quote"):
                with self.subTest(indentation=indentation, boundary=boundary):
                    body = f"A literal ` here\n{' ' * indentation}{boundary}\nRefs #66\n`"
                    result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
                    self.assertEqual(0, result.returncode, result.stderr)
                    self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_review_list_and_setext_boundaries_end_backtick_lookahead(self) -> None:
        boundaries = ("- item", "+ item", "* item", "1. item", "1) item", "---", "===", "* * *", "___")
        for indentation in range(4):
            for boundary in boundaries:
                with self.subTest(indentation=indentation, boundary=boundary):
                    body = f"A literal ` here\n{' ' * indentation}{boundary}\nRefs #66\n`"
                    result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
                    self.assertEqual(0, result.returncode, result.stderr)
                    self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_non_interrupting_lines_preserve_matched_code_span(self) -> None:
        for line in ("#not-a-heading", "2. item", "-not-a-list", "==x"):
            with self.subTest(line=line):
                body = f"A matched ` span\n{line}\nRefs #66\n`"
                result, calls = self.run_job(body, self.fixture_records())
                self.assertEqual(1, result.returncode)
                self.assertIn("must contain a directive line", result.stderr)
                self.assertEqual([], calls)

    def test_review_indented_code_after_non_paragraph_block_is_ignored(self) -> None:
        for boundary in ("# Heading", "## Heading", "---", "***", "___"):
            for indent in ("    ", "\t"):
                with self.subTest(boundary=boundary, indent=repr(indent)):
                    body = f"{boundary}\n{indent}`\nRefs #66\n`"
                    result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
                    self.assertEqual(0, result.returncode, result.stderr)
                    self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_unmatched_backtick_in_same_paragraph_does_not_hide_directive(self) -> None:
        body = "A literal ` character.\nRefs #66"
        result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_unmatched_backticks_preserve_later_matched_code_span_exclusions(self) -> None:
        body = "\n".join(
            (
                "Two unmatched `` backticks before an inline `Fixes #900000` span.",
                "Refs #66",
                "",
                "A literal ` character in an earlier paragraph.",
                "",
                "`Closes #900000`",
            )
        )
        result, calls = self.run_job(body, self.fixture_records())
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_escaped_backtick_does_not_open_a_code_span(self) -> None:
        body = "An escaped \\` backtick.\nRefs #66\nAnd an unmatched ` later."
        result, calls = self.run_job(body, {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_unmatched_backtick_does_not_invert_later_inline_code_span(self) -> None:
        rejected_body = "A literal ` character.\n\n`Fixes #66`"
        result, calls = self.run_job(rejected_body, self.fixture_records())
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

        accepted_body = "A literal ` character.\n\n`inline`\nRefs #66"
        result, calls = self.run_job(accepted_body, {"66": self.fixture_records()["66"]})
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_multiline_double_backtick_code_span_hides_directive_with_single_backtick(self) -> None:
        body = "\n".join(
            (
                "``",
                "single ` inside",
                "Refs #66",
                "``",
            )
        )
        result, calls = self.run_job(body, self.fixture_records())
        self.assertEqual(1, result.returncode)
        self.assertIn("must contain a directive line", result.stderr)
        self.assertEqual([], calls)

    def test_seeded_unmatched_backtick_property(self) -> None:
        seed = 20261212
        cases = 64
        random_source = random.Random(seed)
        keywords = ("closes", "fixes", "resolves", "refs")
        reference_records = self.fixture_records()
        record_numbers = ("66", "900000", "10", "900001")
        unmatched_snippets = (
            "A literal ` character.",
            "Two unmatched `` backticks.",
            "Three unmatched ``` backticks with `inline` inside.",
            "An escaped \\` backtick.",
            "<!-- comment with ` inside -->",
        )
        matched_code_snippets = (
            "`Fixes #900000`",
            "``\nRefs #66\n``",
            "`\nCloses #10\n`",
            "```markdown\nResolves #66\n```",
            "The marker is `<!--`.",
        )

        for case_number in range(cases):
            body: list[str] = []
            for _ in range(random_source.randint(1, 3)):
                body.append(random_source.choice(unmatched_snippets))
                body.append("")
                if random_source.random() < 0.5:
                    body.append(random_source.choice(matched_code_snippets))
                    body.append("")
            body.append("")

            references: list[str] = []
            expected_calls: list[str] = []
            for _ in range(random_source.randint(0, 3)):
                if random_source.random() < 0.5:
                    body.append(random_source.choice(unmatched_snippets))
                number = random_source.choice(record_numbers)
                keyword = random_source.choice(keywords)
                body.append(f"{keyword} #{number}")
                references.append(number)
                expected_calls.append(f"repos/{REPOSITORY}/issues/{number}")
                body.append("")

            issues = {
                number: reference_records[number]
                for number in references
                if number in reference_records
            }
            result, calls = self.run_job("\n".join(body), issues)
            expected_pass = "66" in references
            self.assertEqual(
                expected_pass,
                result.returncode == 0,
                f"case {case_number} with seed {seed}: {result.stderr}",
            )
            self.assertEqual(
                expected_calls,
                calls,
                f"case {case_number} with seed {seed} mismatched API calls",
            )

    def test_closed_issue_reference_fails(self) -> None:
        result, calls = self.run_job(
            "Closes #900000", {"900000": self.fixture_records()["900000"]}
        )
        self.assertEqual(1, result.returncode)
        self.assertIn("None of the referenced numbers", result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/900000"], calls)

    def test_open_pull_request_number_is_not_an_issue(self) -> None:
        result, calls = self.run_job("Fixes #10", {"10": self.fixture_records()["10"]})
        self.assertEqual(1, result.returncode)
        self.assertIn("None of the referenced numbers", result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/10"], calls)

    def test_redirected_issue_from_another_repository_is_rejected(self) -> None:
        foreign_issue = self.issue(repository_url="https://api.github.com/repos/another-org/another-repo")
        result, calls = self.run_job("Refs #77", {"77": foreign_issue})
        self.assertEqual(1, result.returncode)
        self.assertIn("None of the referenced numbers", result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/77"], calls)

    def test_missing_issue_number_fails(self) -> None:
        result, calls = self.run_job("Resolves #900001")
        self.assertEqual(1, result.returncode)
        self.assertIn("None of the referenced numbers", result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/900001"], calls)

    def test_api_failure_is_distinguished_from_invalid_links(self) -> None:
        result, calls = self.run_job("Refs #66", statuses={"66": 503})
        self.assertEqual(1, result.returncode)
        self.assertIn("GitHub API request failed", result.stderr)
        self.assertNotIn("None of the referenced numbers", result.stderr)
        self.assertEqual([f"repos/{REPOSITORY}/issues/66"], calls)

    def test_bots_are_exempt_without_api_requests(self) -> None:
        for author in ("dependabot[bot]", "github-actions[bot]"):
            with self.subTest(author=author):
                result, calls = self.run_job("", author=author)
                self.assertEqual(0, result.returncode, result.stderr)
                self.assertEqual([], calls)

    def test_every_reference_is_checked_and_any_open_issue_qualifies(self) -> None:
        issues = self.fixture_records()
        body = "\n".join(("rEfS #66", "Closes #900000", "FIXES #10"))
        result, calls = self.run_job(body, issues)
        self.assertEqual(0, result.returncode, result.stderr)
        self.assertEqual(
            [
                f"repos/{REPOSITORY}/issues/66",
                f"repos/{REPOSITORY}/issues/900000",
                f"repos/{REPOSITORY}/issues/10",
            ],
            calls,
        )

    def test_body_is_data_not_shell_code(self) -> None:
        with tempfile.TemporaryDirectory() as temporary_directory:
            sentinel = Path(temporary_directory) / "body-was-evaluated"
            body = f"Refs #66\n$(touch {sentinel})"
            result, _ = self.run_job(body, {"66": self.fixture_records()["66"]})
            self.assertEqual(0, result.returncode, result.stderr)
            self.assertFalse(sentinel.exists())

    def test_seeded_issue_reference_property(self) -> None:
        seed = 20261211
        cases = 64
        random_source = random.Random(seed)
        keywords = ("closes", "fixes", "resolves", "refs")
        reference_records = self.fixture_records()
        record_numbers = ("66", "900000", "10", "900001")

        for case_number in range(cases):
            references: list[str] = []
            expected_calls: list[str] = []
            body = [
                "An unlinked #9000 mention",
                "This resolves #66 in prose.",
                "encloses #9001",
                "refs#9002",
                "Fixes #66abc",
                "<!--",
                "Refs #66",
                "Fixes #10",
                "-->",
                "```markdown",
                "Resolves #66",
                "```",
                "    Closes #10",
                "An inline example says `Fixes #66`.",
                "The marker is `<!--`.",
                "Description <!-- first --> <!--",
                "Refs #66",
                "-->",
            ]
            reference_count = random_source.randint(0, 5)

            for _ in range(reference_count):
                number = random_source.choice(record_numbers)
                keyword = random_source.choice(keywords)
                spelling = random_source.choice(
                    (keyword, keyword.upper(), keyword.capitalize(), keyword.swapcase())
                )
                whitespace = random_source.choice((" ", "  ", "\t"))
                body.append(f"{spelling}{whitespace}#{number}.")
                references.append(number)
                expected_calls.append(f"repos/{REPOSITORY}/issues/{number}")

            issues = {
                number: reference_records[number]
                for number in references
                if number in reference_records
            }
            result, calls = self.run_job("\n".join(body), issues)
            expected_pass = "66" in references
            self.assertEqual(
                expected_pass,
                result.returncode == 0,
                f"case {case_number} with seed {seed}: {result.stderr}",
            )
            self.assertEqual(
                expected_calls,
                calls,
                f"case {case_number} did not query every reference",
            )


if __name__ == "__main__":
    unittest.main()
