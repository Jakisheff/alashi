/* @ts-self-types="./alashi_rules_wasm.d.ts" */

/**
 * Процент пустых исходов: (OUTCOMES-SUCCESS_COUNT)/OUTCOMES.
 * @returns {number}
 */
export function donkey_empty_percent() {
    const ret = wasm.donkey_empty_percent();
    return ret;
}

/**
 * Плата за donkey-попытку в минорных единицах (строка: u64 вне JS safe integer).
 * @returns {string}
 */
export function donkey_fee_units() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.donkey_fee_units();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Последний раунд donkey-попытки (в ROUNDS нет следующей Market-фазы).
 * @returns {number}
 */
export function donkey_last_playable_round() {
    const ret = wasm.donkey_last_playable_round();
    return ret;
}

/**
 * Максимальный запас товара, при котором попытка ещё не переполняет u16.
 * @returns {number}
 */
export function donkey_max_goods_before_attempt() {
    const ret = wasm.donkey_max_goods_before_attempt();
    return ret;
}

/**
 * Товаров при успехе donkey-попытки.
 * @returns {number}
 */
export function donkey_reward_goods() {
    const ret = wasm.donkey_reward_goods();
    return ret;
}

/**
 * Процент исходов с выигрышем: SUCCESS_COUNT/OUTCOMES, вычислен, не скопирован.
 * @returns {number}
 */
export function donkey_success_percent() {
    const ret = wasm.donkey_success_percent();
    return ret;
}

/**
 * Эпоха с donkey-лотереей (платная попытка, разрешение только из VRF).
 * @returns {number}
 */
export function epoch_donkey_risk() {
    const ret = wasm.epoch_donkey_risk();
    return ret;
}

/**
 * Правила экономики 90-х применяются к этой эпохе.
 * @param {number} epoch
 * @returns {boolean}
 */
export function has_90s_rules(epoch) {
    const ret = wasm.has_90s_rules(epoch);
    return ret !== 0;
}

/**
 * Wire-имя карты закона (канон `alashi_rules::constants::law_wire_name`).
 * @param {number} card
 * @returns {string}
 */
export function law_wire_name(card) {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.law_wire_name(card);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Меню легальных ходов фракии в текущем состоянии: JSON-строка
 * `{"text":"…","moves":[{"action","service","needs_target","units_key",
 * "units_max","amount_key","amount_min","amount_max","choice_key",
 * "choices"}]}`. Источник тот же, что у арены (`/state` → factions[i]
 * .legal/.legal_text) и ботов: `alashi_rules::legal_actions`. Браузерный
 * агент выбирает пункт меню и проверяет границы до отправки хода —
 * легальность по построению, а не после отказа.
 *
 * Контракт входа (числовой контракт фронта сохранён):
 * - `phase` — wire-имя фазы: lobby|market|action|law|finished|aborted;
 *   неизвестное имя = fail-closed (пустое меню);
 * - деньги (`cash`, `hard`, `license_yield`) — десятичные строки в
 *   минорных единицах (1000000 = 1 alashi), пустая строка = 0;
 * - `acted`/`voted` — фракция уже действовала/голосовала в этой фазе
 *   раунда: арена отдаёт их полями acted/voted, ончейн-клиент
 *   сравнивает stamp: (round << 3) | phase_ordinal;
 * - `barter_offers` — число открытых оферов (лимит проверяет ядро).
 * @param {string} phase
 * @param {number} round
 * @param {number} epoch
 * @param {number} entropy_mode
 * @param {number} law_card
 * @param {number} sold_this_round
 * @param {number} price_shift
 * @param {number} boom
 * @param {boolean} veto_pending
 * @param {boolean} president_is_me
 * @param {boolean} customs_decided
 * @param {string} license_yield
 * @param {number} barter_offers
 * @param {boolean} alive
 * @param {string} cash
 * @param {number} goods
 * @param {number} influence
 * @param {boolean} acted
 * @param {boolean} voted
 * @param {boolean} vote_sold
 * @param {boolean} vote_offer_pending
 * @param {boolean} roof_armed
 * @param {string} hard
 * @param {boolean} insider
 * @returns {string}
 */
export function legal_actions_json(phase, round, epoch, entropy_mode, law_card, sold_this_round, price_shift, boom, veto_pending, president_is_me, customs_decided, license_yield, barter_offers, alive, cash, goods, influence, acted, voted, vote_sold, vote_offer_pending, roof_armed, hard, insider) {
    let deferred25_0;
    let deferred25_1;
    try {
        const val5 = +round;
        const val6 = +epoch;
        const val7 = +entropy_mode;
        const val8 = +law_card;
        const val9 = +sold_this_round;
        const val10 = +price_shift;
        const val11 = +boom;
        const val12 = +veto_pending;
        const val13 = +president_is_me;
        const val14 = +customs_decided;
        const val15 = +barter_offers;
        const val16 = +alive;
        const val17 = +goods;
        const val18 = +influence;
        const val19 = +acted;
        const val20 = +voted;
        const val21 = +vote_sold;
        const val22 = +vote_offer_pending;
        const val23 = +roof_armed;
        const val24 = +insider;
        let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
        try {
            ptr0 = passStringToWasm0(phase, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(license_yield, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passStringToWasm0(cash, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len2 = WASM_VECTOR_LEN;
            ptr3 = passStringToWasm0(hard, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len3 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.legal_actions_json(ptr0, len0, val5, val6, val7, val8, val9, val10, val11, val12, val13, val14, ptr1, len1, val15, val16, ptr2, len2, val17, val18, val19, val20, val21, val22, val23, ptr3, len3, val24);
        deferred25_0 = ret[0];
        deferred25_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred25_0, deferred25_1, 1);
    }
}

/**
 * Версия правил, зашитая в этот артефакт. Клиент может показать её
 * или отказаться интерпретировать события чужой версии.
 * @returns {number}
 */
export function rules_version() {
    const ret = wasm.rules_version();
    return ret >>> 0;
}

/**
 * Всего раундов в партии (граница валидации номера раунда на клиенте).
 * @returns {number}
 */
export function total_rounds() {
    const ret = wasm.total_rounds();
    return ret;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./alashi_rules_wasm_bg.js": import0,
    };
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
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

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('alashi_rules_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
