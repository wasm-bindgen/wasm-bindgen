const kind = (a) => a === undefined ? "none" : `${a.constructor.name}:${Array.from(a)}`;

exports.typedKind = kind;
exports.isView = (a) => a.buffer.byteLength > a.byteLength;
