/* tslint:disable */
/* eslint-disable */

export class Item {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    consume(other: Item): void;
}

export function trusted_export(a: number): number;

export function untrusted_export(a: number, b: string): number;
