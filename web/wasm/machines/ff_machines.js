/* @ts-self-types="./ff_machines.d.ts" */

/**
 * A loader putting logs on a trailer.
 */
export class Landing {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        LandingFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_landing_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    count() {
        const ret = wasm.landing_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Where eight numbers a log sit in memory: x, y, z, a turn as x, y, z, w, and whose it is (0 pile, 1 grapple, 2 truck).
     * @returns {number}
     */
    logs() {
        const ret = wasm.landing_logs(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * The names of the numbers that [`Landing::step`] gives, with commas between them.
     * @returns {string}
     */
    names() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.landing_names(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * `length` and the two radii of the logs in metres, `tons` of wood the truck should carry, the share of it that is on
     * already, and how far out the trailer stands.
     * @param {number} length
     * @param {number} butt
     * @param {number} top
     * @param {number} tons
     * @param {number} ahead
     * @param {number} out
     * @param {number} seed
     */
    constructor(length, butt, top, tons, ahead, out, seed) {
        const ret = wasm.landing_new(length, butt, top, tons, ahead, out, seed);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        LandingFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Four numbers a log: how far its thick and thin ends are from the middle of its weight, and both radii.
     * @returns {Float32Array}
     */
    sizes() {
        const ret = wasm.landing_sizes(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Where the four stakes that hold the pile stand: x and z of each, then their height and half their thickness.
     * @returns {Float32Array}
     */
    stakes() {
        const ret = wasm.landing_stakes(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Moves on by `dt` seconds and returns where the numbers sit in memory.
     * @param {number} dt
     * @returns {number}
     */
    step(dt) {
        const ret = wasm.landing_step(this.__wbg_ptr, dt);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0] >>> 0;
    }
}
if (Symbol.dispose) Landing.prototype[Symbol.dispose] = Landing.prototype.free;

/**
 * A log truck on the road.
 */
export class Rig {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        RigFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_rig_free(ptr, 0);
    }
    /**
     * The names of the numbers that [`Rig::step`] gives, with commas between them.
     * @returns {string}
     */
    names() {
        let deferred2_0;
        let deferred2_1;
        try {
            const ret = wasm.rig_names(this.__wbg_ptr);
            var ptr1 = ret[0];
            var len1 = ret[1];
            if (ret[3]) {
                ptr1 = 0; len1 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * `logs` in kilograms, `speed` in metres a second, `grade` as rise over run.
     * @param {number} logs
     * @param {number} speed
     * @param {number} grade
     * @param {number} seed
     */
    constructor(logs, speed, grade, seed) {
        const ret = wasm.rig_new(logs, speed, grade, seed);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        RigFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} logs
     * @param {number} speed
     * @param {number} grade
     */
    set(logs, speed, grade) {
        wasm.rig_set(this.__wbg_ptr, logs, speed, grade);
    }
    /**
     * Moves on by `dt` seconds and returns where the numbers sit in memory.
     * @param {number} dt
     * @returns {number}
     */
    step(dt) {
        const ret = wasm.rig_step(this.__wbg_ptr, dt);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0] >>> 0;
    }
    /**
     * The middle of the road near the truck. See [`Truck::way`].
     * @param {number} behind
     * @param {number} ahead
     * @param {number} gap
     * @returns {Float32Array}
     */
    way(behind, ahead, gap) {
        const ret = wasm.rig_way(this.__wbg_ptr, behind, ahead, gap);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
}
if (Symbol.dispose) Rig.prototype[Symbol.dispose] = Rig.prototype.free;

/**
 * Trees in the wind.
 */
export class Trees {
    static __wrap(ptr) {
        const obj = Object.create(Trees.prototype);
        obj.__wbg_ptr = ptr;
        TreesFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        TreesFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_trees_free(ptr, 0);
    }
    /**
     * The wind at the treetops over a grid, x and z for each point, for the grass to follow.
     * @param {number} x
     * @param {number} z
     * @param {number} step
     * @param {number} across
     * @param {number} deep
     * @returns {number}
     */
    air(x, z, step, across, deep) {
        const ret = wasm.trees_air(this.__wbg_ptr, x, z, step, across, deep);
        return ret >>> 0;
    }
    /**
     * The same trees, with the 64 branches still to be solved. Call [`Trees::branches`] until it gives 0, and the
     * page can draw in between. Each branch is a beam FrankenSim solves, and all 64 hold up a page for a while.
     * @param {Float32Array} places
     * @param {number} crown
     * @param {number} speed
     * @param {number} toward
     * @param {number} top
     * @param {number} seed
     * @returns {Trees}
     */
    static bare(places, crown, speed, toward, top, seed) {
        const ptr0 = passArrayF32ToWasm0(places, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.trees_bare(ptr0, len0, crown, speed, toward, top, seed);
        return Trees.__wrap(ret);
    }
    /**
     * @param {number} speed
     * @param {number} toward
     * @param {number} top
     * @param {number} seed
     */
    blow(speed, toward, top, seed) {
        wasm.trees_blow(this.__wbg_ptr, speed, toward, top, seed);
    }
    /**
     * Solves up to `n` more branches and gives how many are left.
     * @param {number} n
     * @returns {number}
     */
    branches(n) {
        const ret = wasm.trees_branches(this.__wbg_ptr, n);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0] >>> 0;
    }
    /**
     * Gives every tree its height and trunk width. Returns where eight numbers a tree sit in memory that say how its
     * trunk curves: four for the first way it bends, then four for the second.
     * @param {Float32Array} sizes
     * @returns {number}
     */
    grow(sizes) {
        const ptr0 = passArrayF32ToWasm0(sizes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.trees_grow(this.__wbg_ptr, ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0] >>> 0;
    }
    /**
     * @param {number} tree
     * @returns {number}
     */
    hertz(tree) {
        const ret = wasm.trees_hertz(this.__wbg_ptr, tree);
        return ret;
    }
    /**
     * Where four numbers for each of the 64 branches sit: how far its tip has moved in x, up and z, and its length.
     * @returns {number}
     */
    limbs() {
        const ret = wasm.trees_limbs(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * `places` holds x and z for every tree.
     * @param {Float32Array} places
     * @param {number} crown
     * @param {number} speed
     * @param {number} toward
     * @param {number} top
     * @param {number} seed
     */
    constructor(places, crown, speed, toward, top, seed) {
        const ptr0 = passArrayF32ToWasm0(places, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.trees_new(ptr0, len0, crown, speed, toward, top, seed);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        TreesFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Solves up to `n` more of the rows of solved pines that trees of these heights and trunk widths are read from,
     * and gives how many are left. [`Trees::grow`] solves the rest itself; calling this first until it gives 0 lets
     * the page draw in between.
     * @param {Float32Array} sizes
     * @param {number} n
     * @returns {number}
     */
    rows(sizes, n) {
        const ptr0 = passArrayF32ToWasm0(sizes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.trees_rows(this.__wbg_ptr, ptr0, len0, n);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ret[0] >>> 0;
    }
    /**
     * Moves on by `dt` seconds and returns where the four numbers a tree now sit in memory.
     * @param {number} dt
     * @returns {number}
     */
    step(dt) {
        const ret = wasm.trees_step(this.__wbg_ptr, dt);
        return ret >>> 0;
    }
}
if (Symbol.dispose) Trees.prototype[Symbol.dispose] = Trees.prototype.free;

/**
 * A tree going over, sampled every sixtieth of a second until it lies still.
 * @param {number} height
 * @param {number} dbh
 * @param {number} crown
 * @param {number} spread
 * @returns {Float32Array}
 */
export function fell(height, dbh, crown, spread) {
    const ret = wasm.fell(height, dbh, crown, spread);
    var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * How far open a valve is, from 0 to 1, at an angle past the top of its cylinder's firing stroke. The page cuts the cams
 * from this.
 * @param {boolean} inlet
 * @param {number} at
 * @returns {number}
 */
export function lift(inlet, at) {
    const ret = wasm.lift(inlet, at);
    return ret;
}

/**
 * Profile shifts for two gears of the truck's gearbox, so that the page cuts the same teeth.
 * @param {number} a
 * @param {number} b
 * @returns {Float64Array}
 */
export function shifts(a, b) {
    const ret = wasm.shifts(a, b);
    var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v1;
}

/**
 * The outline of one tooth (or, for a ring, one gap) as x, y pairs. See [`gear::outline`].
 * @param {number} teeth
 * @param {number} module
 * @param {number} pressure
 * @param {number} shift
 * @param {number} thin
 * @param {boolean} internal
 * @param {number} steps
 * @returns {Float32Array}
 */
export function tooth(teeth, module, pressure, shift, thin, internal, steps) {
    const ret = wasm.tooth(teeth, module, pressure, shift, thin, internal, steps);
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_throw_5d9e815e6fdf150f: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
    };
    return {
        __proto__: null,
        "./ff_machines_bg.js": import0,
    };
}

const LandingFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_landing_free(ptr, 1));
const RigFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_rig_free(ptr, 1));
const TreesFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_trees_free(ptr, 1));

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passArrayF32ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 4, 4) >>> 0;
    getFloat32ArrayMemory0().set(arg, ptr / 4);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedFloat32ArrayMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('ff_machines_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
