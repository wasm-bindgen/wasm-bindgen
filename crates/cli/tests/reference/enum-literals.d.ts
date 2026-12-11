/* tslint:disable */
/* eslint-disable */

export type DigitsKind = "auto" | 0 | 1 | -1 | 0.5;
/**
 * A boolean beside strings.
 */

export type ModeKind = true | "x" | "y";
export type Width = "auto" | false | number;

export class Options {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    get digits(): DigitsKind | undefined;
    set digits(value: DigitsKind | null | undefined);
    mode: ModeKind;
}

export function digits_vec_echo(digits: DigitsKind[]): DigitsKind[];

export function mode_echo(mode: ModeKind): ModeKind;

export function option_digits_echo(digits?: DigitsKind | null): DigitsKind | undefined;

export function width_echo(width: Width): Width;
