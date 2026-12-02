/* tslint:disable */
/* eslint-disable */

/**
 * Процент пустых исходов: (OUTCOMES-SUCCESS_COUNT)/OUTCOMES.
 */
export function donkey_empty_percent(): number;

/**
 * Плата за donkey-попытку в минорных единицах (строка: u64 вне JS safe integer).
 */
export function donkey_fee_units(): string;

/**
 * Последний раунд donkey-попытки (в ROUNDS нет следующей Market-фазы).
 */
export function donkey_last_playable_round(): number;

/**
 * Максимальный запас товара, при котором попытка ещё не переполняет u16.
 */
export function donkey_max_goods_before_attempt(): number;

/**
 * Товаров при успехе donkey-попытки.
 */
export function donkey_reward_goods(): number;

/**
 * Процент исходов с выигрышем: SUCCESS_COUNT/OUTCOMES, вычислен, не скопирован.
 */
export function donkey_success_percent(): number;

/**
 * Эпоха с donkey-лотереей (платная попытка, разрешение только из VRF).
 */
export function epoch_donkey_risk(): number;

/**
 * Правила экономики 90-х применяются к этой эпохе.
 */
export function has_90s_rules(epoch: number): boolean;

/**
 * Wire-имя карты закона (канон `alashi_rules::constants::law_wire_name`).
 */
export function law_wire_name(card: number): string;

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
 */
export function legal_actions_json(phase: string, round: number, epoch: number, entropy_mode: number, law_card: number, sold_this_round: number, price_shift: number, boom: number, veto_pending: boolean, president_is_me: boolean, customs_decided: boolean, license_yield: string, barter_offers: number, alive: boolean, cash: string, goods: number, influence: number, acted: boolean, voted: boolean, vote_sold: boolean, vote_offer_pending: boolean, roof_armed: boolean, hard: string, insider: boolean): string;

/**
 * Версия правил, зашитая в этот артефакт. Клиент может показать её
 * или отказаться интерпретировать события чужой версии.
 */
export function rules_version(): number;

/**
 * Всего раундов в партии (граница валидации номера раунда на клиенте).
 */
export function total_rounds(): number;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly donkey_empty_percent: () => number;
    readonly donkey_fee_units: () => [number, number];
    readonly donkey_last_playable_round: () => number;
    readonly donkey_max_goods_before_attempt: () => number;
    readonly donkey_reward_goods: () => number;
    readonly donkey_success_percent: () => number;
    readonly epoch_donkey_risk: () => number;
    readonly has_90s_rules: (a: number) => number;
    readonly law_wire_name: (a: number) => [number, number];
    readonly legal_actions_json: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number, n: number, o: number, p: number, q: number, r: number, s: number, t: number, u: number, v: number, w: number, x: number, y: number, z: number, a1: number, b1: number) => [number, number];
    readonly rules_version: () => number;
    readonly total_rounds: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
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
