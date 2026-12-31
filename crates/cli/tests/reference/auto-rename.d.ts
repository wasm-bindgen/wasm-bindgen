/* tslint:disable */
/* eslint-disable */

export class SomeStruct {
    free(): void;
    [Symbol.dispose](): void;
    constructor(initialValue: number);
    /**
     * @param importedClass
     * @param optionalArg - a converted name
     */
    someMethod(importedClass: any, optionalArg?: number | null): void;
    someField: number;
    computedValue: number;
}

/**
 * The name is explicit, the parameters are converted.
 */
export function explicit_name(someArg: number, explicit_arg: number): void;

export function exportedFunction(someArg: number, _unusedArg: number, arg2d: number): void;
