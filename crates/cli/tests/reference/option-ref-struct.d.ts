/* tslint:disable */
/* eslint-disable */

export class Opt {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    sum(other?: Opt | null): number;
}

export function nullable_option_ref(value?: Opt | null): boolean;

export function nullable_ref(value: Opt | null): number | null;

export function optional_ref(value?: Opt | null): number | undefined;
