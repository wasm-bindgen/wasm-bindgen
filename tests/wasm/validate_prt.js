const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

const assertMovedPtrThrows = f => assert.throws(f, /^TypeError: Attempt to use a moved value$/);

const useMoved = () => {
    const apple = new wasm.Fruit('apple');
    apple.name();
    wasm.eat(apple);
    assertMovedPtrThrows(() => apple.name());
};

const moveMoved = () => {
    const pear = new wasm.Fruit('pear');
    pear.name();
    wasm.eat(pear);
    assertMovedPtrThrows(() => wasm.eat(pear));
};

const methodMoved = () => {
    const quince = new wasm.Fruit('quince');
    quince.name();
    quince.rot();
    assertMovedPtrThrows(() => quince.rot());
};

exports.js_works = () => {
    useMoved();
    moveMoved();
    methodMoved();

    const a = new wasm.Fruit('a');
    a.prop;
    assertMovedPtrThrows(() => a.prop);
    const b = new wasm.Fruit('a');
    b.prop = 3;
    assertMovedPtrThrows(() => { b.prop = 4; });
};
