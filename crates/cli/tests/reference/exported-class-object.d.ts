/* tslint:disable */
/* eslint-disable */

export class Plain {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
}

export class Renamed {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
}

export class Unused {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
}

export function plain_class(): any;

export function renamed_class(): any;

declare class shapes__Square {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
}

export let shapes: {
    Square: typeof shapes__Square,
};

export function square_class(): any;
