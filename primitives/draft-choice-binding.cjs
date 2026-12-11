const DRAFT_HASH_BINDING_ERROR = 'operation.draftHash must match draft.hash';
const DRAFT_CHOICE_BINDING_ERROR = 'draft.choice, operation.payload.choice, and operation.sourceContext.answers.choice must be present together and match';

function draftChoiceBindingErrors(draft, operation) {
  const errors = [];
  if (operation.draftHash !== draft.hash) errors.push(DRAFT_HASH_BINDING_ERROR);

  const answers = operation.sourceContext && operation.sourceContext.answers;
  const choiceFields = [
    { present: Object.hasOwn(draft, 'choice'), value: draft.choice },
    { present: Boolean(operation.payload && Object.hasOwn(operation.payload, 'choice')), value: operation.payload && operation.payload.choice },
    { present: Boolean(answers && Object.hasOwn(answers, 'choice')), value: answers && answers.choice },
  ];
  const allAbsent = choiceFields.every((field) => !field.present);
  const allPresent = choiceFields.every((field) => field.present);
  const allMatch = allPresent && choiceFields.every((field) => field.value === draft.choice);
  if (!allAbsent && !allMatch) errors.push(DRAFT_CHOICE_BINDING_ERROR);

  return errors;
}

module.exports = {
  DRAFT_CHOICE_BINDING_ERROR,
  DRAFT_HASH_BINDING_ERROR,
  draftChoiceBindingErrors,
};
