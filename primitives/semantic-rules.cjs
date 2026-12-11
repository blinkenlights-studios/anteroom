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

function validateSyncMessage(message, errors, context) {
  const events = Array.isArray(message.events) ? message.events : [];
  let previousSequence = -1;
  const ids = new Set();
  events.forEach((event, index) => {
    if (!event || typeof event !== 'object') return;
    if (ids.has(event.id)) errors.push(`events[${index}].id must be unique`);
    ids.add(event.id);
    errors.push(...semanticErrors(event, 'event').map((error) => `events[${index}].${error}`));
    if (event.owner !== message.owner) {
      errors.push(`events[${index}].owner must match sync message owner`);
    }
    if (typeof event.ownerSequence === 'number') {
      if (event.ownerSequence <= previousSequence) {
        errors.push(`events[${index}].ownerSequence must strictly increase`);
      }
      previousSequence = event.ownerSequence;
    }
  });
  if (events.length > 0 && message.cursor !== previousSequence) {
    errors.push('cursor must match the last carried ownerSequence');
  } else if (events.length === 0 && (!context || !Number.isInteger(context.previousCursor)
    || context.previousCursor < 0 || message.cursor !== context.previousCursor)) {
    errors.push('empty message cursor must match the previously validated position');
  }
  for (const [index, item] of (Array.isArray(message.items) ? message.items : []).entries()) {
    if (!item || !item.key || !events.some((event) => event && event.revision === item.revision
      && ['source', 'account', 'object', 'occurrence'].every((key) => event[key] === item.key[key]))) {
      errors.push(`items[${index}] must match a carried event identity and revision`);
    }
  }
}

function semanticErrors(document, schemaStem, context) {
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
    if (!document.revocationChecked) errors.push('revocation must be checked');
    if (document.mode === 'read-only' && document.action === 'change') errors.push('read-only change');
  } else if (schemaStem === 'sync-message') {
    validateSyncMessage(document, errors, context);
  }

  return errors;
}

module.exports = { hasUniqueOptionIds, answerIsOffered, semanticErrors };
