const vm = require('vm');

// Declarations of a classic script: a `let` or a `const` is a global that is
// no property of `globalThis`.
vm.runInThisContext(`
  let free_accessors_let = 1;
  var free_accessors_var = 10;
  const free_accessors_const = 100;
  let free_accessors_null = null;
  let free_accessors_text = 'a';
  var free_accessors_ns = { value: 5, inner: { value: 50 }, text: null };
  Object.defineProperty(free_accessors_ns, 'throwing', {
    get() { throw new Error('namespace getter'); },
    set(_) { throw new Error('namespace setter'); },
  });
  Object.defineProperty(free_accessors_ns, 'getter_only', { get() { return 1; } });
  free_accessors_ns.new = 2;
  free_accessors_ns['a-b'] = 3;
  var free_accessors_frozen = Object.freeze({ value: 1 });
`);

Object.defineProperty(globalThis, 'free_accessors_throwing', {
  get() { throw new Error('global getter'); },
  set(_) { throw new Error('global setter'); },
});

Object.defineProperty(globalThis, 'free_accessors_readonly', { value: 1 });

exports.global_let = () => vm.runInThisContext('free_accessors_let');
exports.global_var = () => vm.runInThisContext('free_accessors_var');
exports.global_ns_value = () => vm.runInThisContext('free_accessors_ns.value');
exports.global_ns_inner_value = () => vm.runInThisContext('free_accessors_ns.inner.value');
exports.bump_globals = () => {
  vm.runInThisContext(`
    free_accessors_let += 1;
    free_accessors_var += 1;
    free_accessors_ns.value += 1;
    free_accessors_ns.inner.value += 1;
  `);
};
exports.own_global = name => Object.prototype.hasOwnProperty.call(globalThis, name);

exports.count = 1;
exports.bump_count = () => {
  exports.count += 1;
};
exports.nothing = null;
exports.config = { level: 3, nested: { label: 'a' } };
exports.replace_config = () => {
  exports.config = { level: 30, nested: { label: 'b' } };
};
exports.config_level = () => exports.config.level;
exports.config_label = () => exports.config.nested.label;
exports.frozen = Object.freeze({ level: 1 });
exports.default = 'the default export';
Object.defineProperty(exports, 'throwing', {
  enumerable: true,
  get() { throw new Error('module getter'); },
});
