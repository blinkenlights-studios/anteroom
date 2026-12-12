#!/bin/sh
# Read-only Infinitary commands for the local Mac screen.
set -eu
axi=/Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi
check_watch() {
    [ "$1" = --for ] && { [ "$2" = 0 ] || [ "$2" = 10 ]; } &&
        [ "$3" = --channel ] && [ "$4" = inf:cards,inf:cards:thread ] && [ "$5" = --json ]
}
valid_id() {
    case "$1" in ''|-*) return 1 ;; esac
}
case "$#:$1:$2" in
  2:allowance:--json) : ;;
  6:watch:--for) check_watch "$2" "$3" "$4" "$5" "$6" ;;
  8:watch:--after) valid_id "$3" && check_watch "$4" "$5" "$6" "$7" "$8" ;;
  3:project:list|3:card:list) [ "$3" = --json ] ;;
  5:card:show) valid_id "$3" && [ "$4" = --full ] && [ "$5" = --json ] ;;
  5:task:list) [ "$3" = --limit ] && [ "$4" = 1000 ] && [ "$5" = --json ] ;;
  4:task:show|4:task:crewmate) valid_id "$3" && [ "$4" = --json ] ;;
  *) exit 1 ;;
esac || exit 1
exec "$axi" "$@"
