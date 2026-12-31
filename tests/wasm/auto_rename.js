const wasm = require('wasm-bindgen-test.js');
const assert = require('assert');

exports.addOne = x => x + 1;
exports.explicit_name = () => 3;
exports._keepsUnderscores_ = () => 4;
exports.to2dArray = () => 5;
exports.alreadyCamel_case = () => 6;
exports.not__snake_case = () => 13;
exports.some_space = { inNamespace: () => 7 };
exports.SOME_CONSTANT = 8;
exports.snake_case_static = 14;
exports.snake_case_type = class {};

exports.ImportedClass = class {
    #prop = 0;

    static staticMethod() {
        return 9;
    }
    get someProp() {
        return this.#prop;
    }
    set someProp(value) {
        this.#prop = value + 1;
    }
    someMethod() {
        return 10;
    }
    get other_prop() {
        return 12;
    }
};

exports.testExports = () => {
    assert.strictEqual(wasm.autoRenamedFunction(1), 2);
    assert.strictEqual(typeof wasm.snake_case_struct, 'function');

    assert.strictEqual(wasm.AutoRenamed.staticMethod(), 1);
    const x = new wasm.AutoRenamed();
    x.firstField = 10;
    x.explicit_field = 11;
    x.type = 12;
    x.hiddenValue = 13;
    assert.deepStrictEqual(x.toJSON(), {
        firstField: 10,
        explicit_field: 11,
        type: 12,
        hiddenValue: 13,
        explicit_getter: 5,
    });
    assert.strictEqual(x.someMethod(), 2);
    assert.strictEqual(x.setNotASetter(), 3);
    assert.strictEqual(x.explicit_method(), 4);
    assert.strictEqual(x.other_block(), 6);
    assert.strictEqual(x.move(), 7);
    assert.strictEqual(x.not_ascii_é(), 8);
    x.free();
};
