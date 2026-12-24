/* tslint:disable */
/* eslint-disable */

export function call_imports(): void;

export function fallible(ok: boolean): [number, number];

export function nested(p: [number, [number, number]]): [number, [number, number]];

export function optional(p?: [number, string] | null): [number, string] | undefined;

export function optional_part(p: [number, [number, number] | null | undefined]): [number, [number, number] | undefined];

export function padded(v: ([string, number])[]): ([string, number])[];

export function pair(p: [number, string]): [number, string];

export function single(p: [number]): [number];

export function tree(p: [number, ([string, [number, number]])[]]): [number, ([string, [number, number]])[]];

export function triple(p: [number, number, boolean]): [number, number, boolean];
