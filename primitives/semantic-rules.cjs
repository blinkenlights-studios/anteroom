function hasUniqueOptionIds(options) {
  const seen = new Set();
  for (const option of options) {
    if (seen.has(option.id)) return false;
    seen.add(option.id);
  }
  return true;
}

function answerIsOffered(options, answerId) {
  return options.some((option) => option.id === answerId);
}

function validateOptionList(options, location, errors) {
  if (!Array.isArray(options) || !options.every((option) => (
    option && typeof option === 'object' && !Array.isArray(option) && typeof option.id === 'string'
  ))) {
    errors.push(`${location} must contain option objects with IDs`);
  } else if (!hasUniqueOptionIds(options)) {
    errors.push(`${location} contains duplicate option IDs`);
  }
}

function validateOperation(operation, location, errors) {
  if (!operation || !operation.sourceContext) return;

  const sourceContextPath = location ? `${location}.sourceContext` : 'sourceContext';
  const options = operation.sourceContext.options;
  if (!Array.isArray(options)) {
    errors.push(`${sourceContextPath}.options is required for a source operation`);
    return;
  }

  validateOptionList(options, `${sourceContextPath}.options`, errors);
  const answers = operation.sourceContext.answers;
  if (answers && Object.hasOwn(answers, 'choice') && !answerIsOffered(options, answers.choice)) {
    errors.push(`${sourceContextPath}.answers.choice must be an offered option ID`);
  }
  if (operation.payload && Object.hasOwn(operation.payload, 'choice')
    && !answerIsOffered(options, operation.payload.choice)) {
    const payloadPath = location ? `${location}.payload` : 'payload';
    errors.push(`${payloadPath}.choice must be an offered option ID`);
  }
}

function semanticErrors(document, schemaStem) {
  const errors = [];
  if (!document || typeof document !== 'object') return errors;

  if (schemaStem === 'ask') {
    validateOptionList(document.options, 'options', errors);
  } else if (schemaStem === 'event' && document.payload && Object.hasOwn(document.payload, 'options')) {
    validateOptionList(document.payload.options, 'payload.options', errors);
  } else if (schemaStem === 'operation') {
    validateOperation(document, '', errors);
  } else if (schemaStem === 'mailbox') {
    validateOperation(document.record, 'record', errors);
    const recordId = document.record && document.record.id;
    if (typeof recordId === 'string') {
      if (document.wakeUp && document.wakeUp.operationId !== recordId) {
        errors.push('wakeUp.operationId must match record.id');
      }
      if (document.acknowledgement && document.acknowledgement.operationId !== recordId) {
        errors.push('acknowledgement.operationId must match record.id');
      }
    }
  } else if (schemaStem === 'transport') {
    if (document.mode === 'read-only' && document.action === 'change') {
      errors.push('read-only transport cannot perform change actions');
    }
    if ((document.transportKind === 'remote' || document.transportKind === 'relay')
      && document.revocationChecked !== true) {
      errors.push('remote transport requires verified revocation status');
    }
  }

  return errors;
}

module.exports = { hasUniqueOptionIds, answerIsOffered, semanticErrors };
