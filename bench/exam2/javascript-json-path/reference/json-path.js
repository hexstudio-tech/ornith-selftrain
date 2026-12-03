const STEP = /\[(\d+)\]|\["((?:[^"\\]|\\["\\])*)"\]|(\.?)([^.[\]]+)/y;

const parse = (path) => {
  const steps = [];
  STEP.lastIndex = 0;
  while (STEP.lastIndex < path.length) {
    const start = STEP.lastIndex;
    const m = STEP.exec(path);
    // a name needs a dot before it, except at the start of the path
    if (!m || (m[4] !== undefined && (m[3] === '.') === (start === 0))) throw new Error(`invalid path: ${path}`);
    if (m[1] !== undefined) steps.push(Number(m[1]));
    else if (m[2] !== undefined) steps.push(m[2].replace(/\\(.)/gs, '$1'));
    else steps.push(m[4]);
  }
  return steps;
};

const fits = (data, step) =>
  typeof step === 'number' ? Array.isArray(data) : data !== null && typeof data === 'object' && !Array.isArray(data);

const has = (data, step) => fits(data, step) && Object.hasOwn(data, step);

const withStep = (data, step, value) => {
  if (Array.isArray(data)) {
    const copy = data.slice();
    while (copy.length < step) copy.push(null);
    copy[step] = value;
    return copy;
  }
  return { ...data, [step]: value };
};

export const get = (data, path) => {
  for (const step of parse(path)) {
    if (!has(data, step)) return undefined;
    data = data[step];
  }
  return data;
};

export const set = (data, path, value) => {
  const steps = parse(path);
  const go = (node, i) => {
    if (i === steps.length) return value;
    const step = steps[i];
    if (node === undefined) node = typeof step === 'number' ? [] : {};
    if (!fits(node, step)) throw new Error(`type mismatch: ${path}`);
    const present = has(node, step);
    const next = go(present ? node[step] : undefined, i + 1);
    return present && Object.is(node[step], next) ? node : withStep(node, step, next);
  };
  return go(data, 0);
};

export const remove = (data, path) => {
  const steps = parse(path);
  const go = (node, i) => {
    if (i === steps.length) return undefined;
    const step = steps[i];
    if (!has(node, step)) return node;
    if (i < steps.length - 1) {
      const next = go(node[step], i + 1);
      return next === node[step] ? node : withStep(node, step, next);
    }
    if (Array.isArray(node)) return node.filter((_, k) => k !== step);
    const { [step]: _, ...rest } = node;
    return rest;
  };
  return go(data, 0);
};
