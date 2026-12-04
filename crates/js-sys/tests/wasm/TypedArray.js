const kind = (a) => a === undefined ? "none" : `${a.constructor.name}:${Array.from(a)}`;

exports.typedKind = kind;
exports.typedKinds = (list) => list.map(kind).join("|");
exports.isView = (a) => a.buffer.byteLength > a.byteLength;
exports.sameList = (list) => list;
