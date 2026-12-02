// Канонические игровые термины из одного источника: WASM-сборка крейта
// alashi-rules (frontend/src/rules-wasm, генерируется tools/build_rules_wasm.sh
// из ../rules-wasm). display-тексты живут здесь и привязаны к wire-ключам,
// не к индексам карт: числовые id может знать только rules-крейт.
import {
  donkey_empty_percent,
  donkey_fee_units,
  donkey_last_playable_round,
  donkey_max_goods_before_attempt,
  donkey_reward_goods,
  donkey_success_percent,
  law_wire_name,
  legal_actions_json,
  rules_version,
  total_rounds,
} from '../rules-wasm/alashi_rules_wasm.js'

/**
 * WASM-модуль обязан быть инициализирован до первого вызова функций канона.
 * Браузер: src/rules/browserInit.ts (вызывается из main.tsx до рендера).
 * Node-чеки: scripts/nodeRulesInit.ts. Здесь только чистие обёртки.
 */

export function rulesVersion(): number {
  return rules_version()
}

export function lawWireName(card: number): string {
  return law_wire_name(card)
}

export function donkeyTerms(): { feeUnits: string; goods: number; successPercent: number; emptyPercent: number } {
  return {
    feeUnits: donkey_fee_units(),
    goods: donkey_reward_goods(),
    successPercent: donkey_success_percent(),
    emptyPercent: donkey_empty_percent(),
  }
}

export function donkeyLimits(): { minCashUnits: string; maxGoodsBeforeAttempt: number; lastPlayableRound: number } {
  return {
    minCashUnits: donkey_fee_units(),
    maxGoodsBeforeAttempt: donkey_max_goods_before_attempt(),
    lastPlayableRound: donkey_last_playable_round(),
  }
}

export function totalRounds(): number {
  return total_rounds()
}

// --- Меню легальных ходов (legal_actions из rules) ---

/** Скалярный вход меню: то, что видно из state арены или ончейн-аккаунтов. */
export interface LegalActionsInput {
  /** wire-имя фазы: lobby|market|action|law|finished|aborted */
  phase: string
  round: number
  epoch: number
  entropyMode: number
  lawCard: number
  soldThisRound: number
  priceShift: number
  boom: number
  vetoPending: boolean
  presidentIsMe: boolean
  customsDecided: boolean
  /** минорные единицы десятичной строкой ('0' = нет) */
  licenseYieldUnits: string
  barterOffers: number
  alive: boolean
  /** минорные единицы десятичной строкой */
  cashUnits: string
  goods: number
  influence: number
  acted: boolean
  voted: boolean
  voteSold: boolean
  voteOfferPending: boolean
  roofArmed: boolean
  /** минорные единицы десятичной строкой */
  hardUnits: string
  insider: boolean
}

/** Один пункт меню: wire-имя и границы параметров (минорные единицы). */
export interface LegalMove {
  action: string
  service: boolean
  needs_target: boolean
  units_key: string
  units_max: number
  amount_key: string
  amount_min: number | null
  amount_max: number | null
  choice_key: string
  choices: string[]
}

export interface LegalMenu {
  /** каноническая строка legal_menu_text (для промпта/подсказки) */
  text: string
  moves: LegalMove[]
}

/**
 * Меню легальных ходов из WASM-канона правил. Тот же источник, что у
 * арены (/state → factions[i].legal) и ботов: агент/UI показывает только
 * пункты меню, границы units/amount уже проверены ядром.
 */
export function legalActionsMenu(input: LegalActionsInput): LegalMenu {
  return JSON.parse(
    legal_actions_json(
      input.phase,
      input.round,
      input.epoch,
      input.entropyMode,
      input.lawCard,
      input.soldThisRound,
      input.priceShift,
      input.boom,
      input.vetoPending,
      input.presidentIsMe,
      input.customsDecided,
      input.licenseYieldUnits,
      input.barterOffers,
      input.alive,
      input.cashUnits,
      input.goods,
      input.influence,
      input.acted,
      input.voted,
      input.voteSold,
      input.voteOfferPending,
      input.roofArmed,
      input.hardUnits,
      input.insider,
    ),
  )
}

// Display-имена: ключи обязаны совпадать с wire-именами rules-крейта
// (alashi_rules::constants::law_wire_name); проверяется rules-wasm-check.
const LAW_DISPLAY: Record<string, string> = {
  status_quo: 'Status quo',
  tax_10: 'Tax 10%',
  tax_20: 'Tax 20%',
  subsidy_produce: 'Production subsidy',
  subsidy_poor: 'Subsidy for the poorest',
  subsidy_rich: 'Subsidy for the richest',
  embargo: 'Embargo',
  boom: 'Boom',
  vzaimozachet: 'Mutual offset',
}

/** Человекочитаемое имя карты по числовому id (через wire-ключ канона). */
export function lawDisplayName(card: number | undefined): string {
  if (card === undefined) return 'card unavailable'
  const wire = lawWireName(card)
  return LAW_DISPLAY[wire] ?? `Card #${card}`
}

/** Display-имя для wire-ключа (для метаданных, пришедших уже строкой). */
export function lawDisplayForWire(wire: string): string {
  return LAW_DISPLAY[wire] ?? wire.replaceAll('_', ' ')
}
