/* tslint:disable */
/* eslint-disable */

export class Store {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    bytes(): Uint8Array;
    floats(): Float64Array;
    strs(): string[];
    text(): string;
    values(): any[];
}

export function leaked_mut(): Uint8Array | undefined;

export function static_option(): Uint8Array | undefined;

export function static_result(): Uint8Array;
