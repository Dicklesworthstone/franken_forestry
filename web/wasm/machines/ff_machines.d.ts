/* tslint:disable */
/* eslint-disable */

/**
 * A loader putting logs on a trailer.
 */
export class Landing {
    free(): void;
    [Symbol.dispose](): void;
    count(): number;
    /**
     * Where eight numbers a log sit in memory: x, y, z, a turn as x, y, z, w, and whose it is (0 pile, 1 grapple, 2 truck).
     */
    logs(): number;
    /**
     * The names of the numbers that [`Landing::step`] gives, with commas between them.
     */
    names(): string;
    /**
     * `length` and the two radii of the logs in metres, `tons` of wood the truck should carry, the share of it that is on
     * already, and how far out the trailer stands.
     */
    constructor(length: number, butt: number, top: number, tons: number, ahead: number, out: number, seed: number);
    /**
     * Four numbers a log: how far its thick and thin ends are from the middle of its weight, and both radii.
     */
    sizes(): Float32Array;
    /**
     * Where the four stakes that hold the pile stand: x and z of each, then their height and half their thickness.
     */
    stakes(): Float32Array;
    /**
     * Moves on by `dt` seconds and returns where the numbers sit in memory.
     */
    step(dt: number): number;
}

/**
 * A log truck on the road.
 */
export class Rig {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * The names of the numbers that [`Rig::step`] gives, with commas between them.
     */
    names(): string;
    /**
     * `logs` in kilograms, `speed` in metres a second, `grade` as rise over run.
     */
    constructor(logs: number, speed: number, grade: number, seed: number);
    set(logs: number, speed: number, grade: number): void;
    /**
     * Moves on by `dt` seconds and returns where the numbers sit in memory.
     */
    step(dt: number): number;
    /**
     * The middle of the road near the truck. See [`Truck::way`].
     */
    way(behind: number, ahead: number, gap: number): Float32Array;
}

/**
 * Trees in the wind.
 */
export class Trees {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * The wind at the treetops over a grid, x and z for each point, for the grass to follow.
     */
    air(x: number, z: number, step: number, across: number, deep: number): number;
    /**
     * The same trees, with the 64 branches still to be solved. Call [`Trees::branches`] until it gives 0, and the
     * page can draw in between. Each branch is a beam FrankenSim solves, and all 64 hold up a page for a while.
     */
    static bare(places: Float32Array, crown: number, speed: number, toward: number, top: number, seed: number): Trees;
    blow(speed: number, toward: number, top: number, seed: number): void;
    /**
     * Solves up to `n` more branches and gives how many are left.
     */
    branches(n: number): number;
    /**
     * Gives every tree its height and trunk width. Returns where eight numbers a tree sit in memory that say how its
     * trunk curves: four for the first way it bends, then four for the second.
     */
    grow(sizes: Float32Array): number;
    hertz(tree: number): number;
    /**
     * Where four numbers for each of the 64 branches sit: how far its tip has moved in x, up and z, and its length.
     */
    limbs(): number;
    /**
     * `places` holds x and z for every tree.
     */
    constructor(places: Float32Array, crown: number, speed: number, toward: number, top: number, seed: number);
    /**
     * Solves up to `n` more of the rows of solved pines that trees of these heights and trunk widths are read from,
     * and gives how many are left. [`Trees::grow`] solves the rest itself; calling this first until it gives 0 lets
     * the page draw in between.
     */
    rows(sizes: Float32Array, n: number): number;
    /**
     * Moves on by `dt` seconds and returns where the four numbers a tree now sit in memory.
     */
    step(dt: number): number;
}

/**
 * A tree going over, sampled every sixtieth of a second until it lies still.
 */
export function fell(height: number, dbh: number, crown: number, spread: number): Float32Array;

/**
 * How far open a valve is, from 0 to 1, at an angle past the top of its cylinder's firing stroke. The page cuts the cams
 * from this.
 */
export function lift(inlet: boolean, at: number): number;

/**
 * Profile shifts for two gears of the truck's gearbox, so that the page cuts the same teeth.
 */
export function shifts(a: number, b: number): Float64Array;

/**
 * The outline of one tooth (or, for a ring, one gap) as x, y pairs. See [`gear::outline`].
 */
export function tooth(teeth: number, module: number, pressure: number, shift: number, thin: number, internal: boolean, steps: number): Float32Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_landing_free: (a: number, b: number) => void;
    readonly __wbg_rig_free: (a: number, b: number) => void;
    readonly __wbg_trees_free: (a: number, b: number) => void;
    readonly fell: (a: number, b: number, c: number, d: number) => [number, number];
    readonly landing_count: (a: number) => number;
    readonly landing_logs: (a: number) => number;
    readonly landing_names: (a: number) => [number, number];
    readonly landing_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number];
    readonly landing_sizes: (a: number) => [number, number];
    readonly landing_stakes: (a: number) => [number, number];
    readonly landing_step: (a: number, b: number) => [number, number, number];
    readonly lift: (a: number, b: number) => number;
    readonly rig_names: (a: number) => [number, number, number, number];
    readonly rig_new: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly rig_set: (a: number, b: number, c: number, d: number) => void;
    readonly rig_step: (a: number, b: number) => [number, number, number];
    readonly rig_way: (a: number, b: number, c: number, d: number) => [number, number];
    readonly shifts: (a: number, b: number) => [number, number];
    readonly tooth: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number, number];
    readonly trees_air: (a: number, b: number, c: number, d: number, e: number, f: number) => number;
    readonly trees_bare: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => number;
    readonly trees_blow: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly trees_branches: (a: number, b: number) => [number, number, number];
    readonly trees_grow: (a: number, b: number, c: number) => [number, number, number];
    readonly trees_hertz: (a: number, b: number) => number;
    readonly trees_limbs: (a: number) => number;
    readonly trees_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number];
    readonly trees_rows: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly trees_step: (a: number, b: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
