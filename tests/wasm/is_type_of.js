class Shape {
  constructor(sides) {
    this.sides = sides;
  }
}

class Circle {}

class Polygon {
  constructor(sides) {
    this.sides = sides;
  }
}

class Pentagon {
  constructor() {
    this.sides = 5;
  }
}
Pentagon.Circle = Circle;

class Halted extends Error {
  constructor(name) {
    super('halted');
    this.name = name;
  }
}

globalThis.property = class {
  constructor(kind) {
    this.kind = kind;
  }
};

globalThis.result = class {
  constructor(kind) {
    this.kind = kind;
  }
};

globalThis.webkitTypeTestPrefixed = class {
  constructor(kind) {
    this.kind = kind;
  }
};

// A class of this module under the name of a global, which a test that
// names the global must not take for it.
const GlobalDate = globalThis.Date;
class Date {
  constructor() {
    this.tagged = true;
  }
}

class WidgetA {}
class WidgetB {}

// The properties that a test has read of a value made by `ordered`.
let reads = [];

// A value whose `kind`, `content` and `after` are those given, where `after`
// is a property only if it is given, and which records what is read of it.
const ordered = (kind, content, after) => new Proxy({}, {
  has(_, name) {
    reads.push(name);
    return after;
  },
  get(_, name) {
    reads.push(name);
    return { kind, content }[name];
  },
});

const values = {
  null: () => null,
  undefined: () => undefined,
  number: () => 1,
  string: () => 'body',
  function: () => Object.assign(() => {}, { kind: 'ok', body: 1, bodyUsed: 1 }),
  empty: () => ({}),
  array: () => [],
  arrayLike: () => Object.setPrototypeOf([], null),

  stored: () => ({ key: 'a' }),
  storedBody: () => ({ key: 'b', body: 'text', bodyUsed: false }),
  storedBodyInherited: () => Object.create({ body: 'text' }, { bodyUsed: { value: undefined } }),
  storedHalfBody: () => ({ key: 'c', body: 'text' }),

  ok: () => ({ kind: 'ok' }),
  fail: () => ({ kind: 'fail' }),
  fatal: () => ({ kind: 'fatal', code: 1 }),
  fatalOther: () => ({ kind: 'fatal', code: 2 }),
  fatalString: () => ({ kind: 'fatal', code: '1' }),
  fatalNull: () => ({ kind: 'fatal', code: null }),
  fatalFalse: () => ({ kind: 'fatal', code: false }),
  fatalZero: () => ({ kind: 'fatal', code: 0 }),
  fatalBare: () => ({ kind: 'fatal' }),

  literals: () => ({ count: 2, ratio: -1.5, ready: true, 'last-error': null }),
  literalsCount: () => ({ count: 3, ratio: -1.5, ready: true, 'last-error': null }),
  literalsRatio: () => ({ count: 2, ratio: 1.5, ready: true, 'last-error': null }),
  literalsReady: () => ({ count: 2, ratio: -1.5, ready: 1, 'last-error': null }),
  literalsLastError: () => ({ count: 2, ratio: -1.5, ready: true }),

  names: () => ({ 'content-type': 0, type: 0, class: 'x', 'quo"te': 'a\\b"c' }),
  namesQuote: () => ({ 'content-type': 0, type: 0, class: 'x', 'quo"te': 'a\\b' }),
  literalNames: () => ({ true: 0, false: 1, null: null }),
  literalNamesFalse: () => ({ true: 0, false: false }),
  keywordNames: () => ({ false: 'x', type: undefined }),

  shape: () => new Shape(3),
  square: () => new Shape(4),
  squareLike: () => ({ sides: 4 }),
  circle: () => new Circle(),
  polygon: () => new Polygon(4),
  triangle: () => new Polygon(3),
  pentagon: () => new Pentagon(),
  polygonFive: () => new Polygon(5),

  date: () => new GlobalDate(0),
  taggedDate: () => Object.assign(new GlobalDate(0), { tagged: true }),
  moduleDate: () => new Date(),
  widgetA: () => new WidgetA(),
  widgetB: () => new WidgetB(),

  shorthand: () => ({ 'last-error': undefined, kind: 'fail', type: 0 }),
  shorthandKind: () => ({ 'last-error': undefined, kind: 'fatal', type: 0 }),
  shorthandType: () => ({ 'last-error': undefined, kind: 'fail' }),

  error: () => new Error('plain'),
  abort: () => Object.assign(new Error('aborted'), { name: 'AbortError' }),
  abortLike: () => ({ name: 'AbortError' }),
  halted: () => new Halted('Halted'),
  haltedOther: () => new Halted('Other'),
  propertyOk: () => new globalThis.property('ok'),
  propertyDone: () => new globalThis.property('done'),
  resultOk: () => new globalThis.result('ok'),
  resultDone: () => new globalThis.result('done'),
  prefixedOk: () => new globalThis.webkitTypeTestPrefixed('ok'),
  prefixedDone: () => new globalThis.webkitTypeTestPrefixed('done'),

  ordered: () => ordered('ok', 'hi', true),
  orderedKind: () => ordered('fail', 'hi', true),
  orderedContent: () => ordered('ok', 1, true),
  orderedAfter: () => ordered('ok', 'hi', false),
  orderedNull: () => ordered('ok', null, true),

  throwingGetter: () => ({ get kind() { throw new Error('getter'); } }),
  throwingProxy: () => new Proxy({}, {
    has() { throw new Error('has'); },
    get() { throw new Error('get'); },
    getPrototypeOf() { throw new Error('getPrototypeOf'); },
  }),
};

exports.Shape = Shape;
exports.Circle = Circle;
exports.Halted = Halted;
exports.shapes = { Polygon, nested: { Polygon } };
exports.default = Pentagon;
exports.Date = Date;
exports.WidgetA = WidgetA;
exports.WidgetB = WidgetB;

exports.type_test_value = name => values[name]();
exports.type_test_reads = () => reads.splice(0);
exports.type_test_stored = name => values[name]();
exports.type_test_outcome = name => values[name]();
exports.type_test_figure = name => values[name]();
