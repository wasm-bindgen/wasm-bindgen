const wasm = require('wasm-bindgen-test.js');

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
  negative: () => -1,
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

  contentString: () => ({ content: 'hi' }),
  contentNumber: () => ({ content: 1 }),
  contentBoolean: () => ({ content: false }),
  contentTrue: () => ({ content: true }),
  contentOtherString: () => ({ content: 'ho' }),
  contentBigInt: () => ({ content: 1n }),
  contentArray: () => ({ content: [] }),
  contentNoPrototypeArray: () => ({ content: Object.setPrototypeOf([], null) }),
  contentShape: () => ({ content: new Shape(3) }),
  contentPolygon: () => ({ content: new Polygon(3) }),
  contentCircle: () => ({ content: new Circle() }),
  contentPentagon: () => ({ content: new Pentagon() }),
  contentProperty: () => ({ content: new globalThis.property('ok') }),
  contentResult: () => ({ content: new globalThis.result('ok') }),
  contentPrefixed: () => ({ content: new globalThis.webkitTypeTestPrefixed('ok') }),
  contentDate: () => ({ content: new GlobalDate(0) }),
  contentModuleDate: () => ({ content: new Date() }),
  contentWidgetA: () => ({ content: new WidgetA() }),
  contentWidgetB: () => ({ content: new WidgetB() }),
  contentNull: () => ({ content: null }),
  contentUndefined: () => ({ content: undefined }),
  contentObject: () => ({ content: {} }),
  contentStringObject: () => ({ content: new String('hi') }),
  contentArrayLike: () => ({ content: { length: 0 } }),
  contentFunction: () => ({ content: () => {} }),
  contentThrows: () => ({ get content() { throw new Error('getter'); } }),

  mixedSquare: () => Object.assign(new Shape(4), { tags: [], label: undefined }),
  mixedSquareSides: () => Object.assign(new Shape(3), { tags: [], label: undefined }),
  mixedSquareTags: () => Object.assign(new Shape(4), { tags: 'a', label: undefined }),
  mixedSquareLabel: () => Object.assign(new Shape(4), { tags: [] }),
  mixedSquareLike: () => ({ sides: 4, tags: [], label: undefined }),
  mixedUser: () => ({ role: 'user', content: [], id: 1, 'content-type': 'text', type: new Circle() }),
  mixedUserRole: () => ({ role: 'system', content: [], id: 1, 'content-type': 'text', type: new Circle() }),
  mixedUserContent: () => ({ role: 'user', content: 'hi', id: 1, 'content-type': 'text', type: new Circle() }),
  mixedUserId: () => ({ role: 'user', content: [], 'content-type': 'text', type: new Circle() }),
  mixedUserContentType: () => ({ role: 'user', content: [], id: 1, 'content-type': 1, type: new Circle() }),
  mixedUserType: () => ({ role: 'user', content: [], id: 1, 'content-type': 'text', type: new Shape(1) }),

  bodyArray: () => ({ body: 'text', content: [], bodyUsed: false }),
  bodyDate: () => ({ body: 'text', content: new GlobalDate(0), bodyUsed: false }),
  bodyString: () => ({ body: 'text', content: 'hi', bodyUsed: false }),
  bodyUnused: () => ({ body: 'text', content: [] }),

  messageUser: () => ({ role: 'user', content: [] }),
  messageSystem: () => ({ role: 'system', content: ['text'] }),
  easyUser: () => ({ role: 'user', content: 'hi' }),
  easyAssistant: () => ({ role: 'assistant', content: [] }),
  easyArrayLike: () => ({ role: 'user', content: { length: 0 } }),
  easyThrows: () => ({ role: 'user', get content() { throw new Error('getter'); } }),

  loading: () => 'loading',
  squareKind: () => ({ kind: 'square', sides: 4 }),
  coded: () => Object.assign(new Error('coded'), { code: 1 }),
  codedLike: () => ({ name: 'Error', code: 1 }),

  ordered: () => ordered('ok', 'hi', true),
  orderedKind: () => ordered('fail', 'hi', true),
  orderedContent: () => ordered('ok', 1, true),
  orderedAfter: () => ordered('ok', 'hi', false),
  orderedAbsent: () => ordered('ok', undefined, true),
  orderedNull: () => ordered('ok', null, true),
  orderedArray: () => ordered('ok', [], true),
  orderedShape: () => ordered('ok', new Shape(3), true),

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
exports.type_test_content = content => ({ content });
exports.type_test_reads = () => reads.splice(0);
exports.type_test_send_item = name => values[name]();
exports.type_test_send_item_option = name => values[name]();
exports.type_test_send_item_async = async name => values[name]();
exports.type_test_send_item_caught = async name => values[name]();
exports.type_test_send_item_export = name => wasm.type_test_send_item_variant(values[name]());
exports.type_test_send_item_option_export = name => wasm.type_test_send_item_option_variant(values[name]());
exports.type_test_send_items = names => names.map(name => values[name]());
exports.type_test_send_items_export = names => wasm.type_test_send_item_variants(names.map(name => values[name]()));
exports.type_test_tested = name => values[name]();
exports.type_test_classed = value => value;
exports.type_test_stored = name => values[name]();
exports.type_test_outcome = name => values[name]();
exports.type_test_figure = name => values[name]();
