const ABSOLUTE_PATH = /^(?:\/|[A-Za-z]:\/)/;
const ABSOLUTE_NODE_URI = /^(?:node-)?[^:]+:\/\/[^/]+\/(?:\/|[A-Za-z]:\/)/;
const SENSITIVE_COMPONENT = /(?:^|\/)\.(?:worktrees(?:\/|$)|env[^/]*(?:\/|$))/i;
const OPERATIONAL_COMPONENT = /(?:^|\/)(?:logs|workspaces|attachments)(?:\/|$)/i;

export function privatePathReason(value) {
  if (typeof value !== 'string') return null;

  const normalized = value.replaceAll('\\', '/');
  if (ABSOLUTE_PATH.test(normalized) || ABSOLUTE_NODE_URI.test(normalized)) {
    return 'checkout-specific absolute path';
  }
  if (SENSITIVE_COMPONENT.test(normalized)) return 'sensitive path';
  if (OPERATIONAL_COMPONENT.test(normalized)) return 'Hermes operational path';
  return null;
}

function assertPublicValue(value, field, seen) {
  const reason = privatePathReason(value);
  if (reason) {
    throw new Error(`refusing ${reason} in label ${field}: ${value}`);
  }
  if (value === null || typeof value !== 'object' || seen.has(value)) return;

  seen.add(value);
  for (const [childField, childValue] of Object.entries(value)) {
    assertPublicValue(childValue, field ? `${field}.${childField}` : childField, seen);
  }
}

export function assertPublicLabels(labels) {
  const seen = new WeakSet();
  for (const label of labels) {
    for (const [field, value] of Object.entries(label)) {
      assertPublicValue(value, field, seen);
    }
  }
}