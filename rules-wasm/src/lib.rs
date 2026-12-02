//! alashi-rules-wasm: тонкий клиентский слой над каноническими правилами.
//!
//! Единственный источник правил — крейт `alashi-rules`; здесь только
//! wasm-bindgen обёртка. Экспортируется семантика (wire-имена карт,
//! donkey-условия, эпохи), но не презентационные тексты: display-строки
//! живут во фронтенде и привязываются к wire-ключам, не к индексам.
//!
//! Числовой контракт повторяет уже принятый во фронте: деньги —
//! десятичные строки (u64 вне safe integer), количества — числа.

use wasm_bindgen::prelude::*;

use alashi_rules::constants::{
    self as rules, DONKEY_RISK_FEE, DONKEY_RISK_OUTCOMES, DONKEY_RISK_REWARD,
    DONKEY_RISK_SUCCESS_COUNT, EPOCH_DONKEY_RISK, ROUNDS, RULES_VERSION,
};
use alashi_rules::legal::{legal_actions, legal_menu_text};
use alashi_rules::state::{BarterOfferRec, Faction, Game, Phase};
// Pubkey через реэкспорт rules (правило крейта: downstream без прямой
// зависимости от anchor-lang).
use alashi_rules::anchor_lang::prelude::Pubkey;

/// Версия правил, зашитая в этот артефакт. Клиент может показать её
/// или отказаться интерпретировать события чужой версии.
#[wasm_bindgen]
pub fn rules_version() -> u32 {
    RULES_VERSION
}

/// Wire-имя карты закона (канон `alashi_rules::constants::law_wire_name`).
#[wasm_bindgen]
pub fn law_wire_name(card: u8) -> String {
    rules::law_wire_name(card).into()
}

/// Плата за donkey-попытку в минорных единицах (строка: u64 вне JS safe integer).
#[wasm_bindgen]
pub fn donkey_fee_units() -> String {
    DONKEY_RISK_FEE.to_string()
}

/// Товаров при успехе donkey-попытки.
#[wasm_bindgen]
pub fn donkey_reward_goods() -> u16 {
    DONKEY_RISK_REWARD
}

/// Процент исходов с выигрышем: SUCCESS_COUNT/OUTCOMES, вычислен, не скопирован.
#[wasm_bindgen]
pub fn donkey_success_percent() -> u8 {
    (DONKEY_RISK_SUCCESS_COUNT as u16 * 100 / DONKEY_RISK_OUTCOMES as u16) as u8
}

/// Процент пустых исходов: (OUTCOMES-SUCCESS_COUNT)/OUTCOMES.
#[wasm_bindgen]
pub fn donkey_empty_percent() -> u8 {
    ((DONKEY_RISK_OUTCOMES - DONKEY_RISK_SUCCESS_COUNT) as u16 * 100
        / DONKEY_RISK_OUTCOMES as u16) as u8
}

/// Максимальный запас товара, при котором попытка ещё не переполняет u16.
#[wasm_bindgen]
pub fn donkey_max_goods_before_attempt() -> u16 {
    u16::MAX - DONKEY_RISK_REWARD
}

/// Последний раунд donkey-попытки (в ROUNDS нет следующей Market-фазы).
#[wasm_bindgen]
pub fn donkey_last_playable_round() -> u8 {
    ROUNDS - 1
}

/// Всего раундов в партии (граница валидации номера раунда на клиенте).
#[wasm_bindgen]
pub fn total_rounds() -> u8 {
    ROUNDS
}

/// Эпоха с donkey-лотереей (платная попытка, разрешение только из VRF).
#[wasm_bindgen]
pub fn epoch_donkey_risk() -> u8 {
    EPOCH_DONKEY_RISK
}

/// Правила экономики 90-х применяются к этой эпохе.
#[wasm_bindgen]
pub fn has_90s_rules(epoch: u8) -> bool {
    rules::has_90s_rules(epoch)
}

/// Меню легальных ходов фракии в текущем состоянии: JSON-строка
/// `{"text":"…","moves":[{"action","service","needs_target","units_key",
/// "units_max","amount_key","amount_min","amount_max","choice_key",
/// "choices"}]}`. Источник тот же, что у арены (`/state` → factions[i]
/// .legal/.legal_text) и ботов: `alashi_rules::legal_actions`. Браузерный
/// агент выбирает пункт меню и проверяет границы до отправки хода —
/// легальность по построению, а не после отказа.
///
/// Контракт входа (числовой контракт фронта сохранён):
/// - `phase` — wire-имя фазы: lobby|market|action|law|finished|aborted;
///   неизвестное имя = fail-closed (пустое меню);
/// - деньги (`cash`, `hard`, `license_yield`) — десятичные строки в
///   минорных единицах (1000000 = 1 alashi), пустая строка = 0;
/// - `acted`/`voted` — фракция уже действовала/голосовала в этой фазе
///   раунда: арена отдаёт их полями acted/voted, ончейн-клиент
///   сравнивает stamp: (round << 3) | phase_ordinal;
/// - `barter_offers` — число открытых оферов (лимит проверяет ядро).
#[wasm_bindgen]
pub fn legal_actions_json(
    phase: &str,
    round: u8,
    epoch: u8,
    entropy_mode: u8,
    law_card: u8,
    sold_this_round: u16,
    price_shift: i8,
    boom: u8,
    veto_pending: bool,
    president_is_me: bool,
    customs_decided: bool,
    license_yield: &str,
    barter_offers: u16,
    alive: bool,
    cash: &str,
    goods: u16,
    influence: u16,
    acted: bool,
    voted: bool,
    vote_sold: bool,
    vote_offer_pending: bool,
    roof_armed: bool,
    hard: &str,
    insider: bool,
) -> String {
    let phase_enum = match phase {
        "lobby" => Phase::Lobby,
        "market" => Phase::Market,
        "action" => Phase::Action,
        "law" => Phase::Law,
        "finished" => Phase::Finished,
        "aborted" => Phase::Aborted,
        _ => Phase::Aborted,
    };
    let money = |s: &str| s.parse::<u64>().unwrap_or(0);
    let stamp = ((round as u16) << 3) | phase_enum as u16;
    // Сентинелы вместо Pubkey-сравнений: кошелёк = default (он же «нет
    // офера продажи голоса»), президент и чужой адресат различаются
    // булевыми флагами вызывающей стороны.
    let wallet = Pubkey::default();
    let other = Pubkey::new_from_array([7u8; 32]);
    let mut game = Game {
        phase: phase_enum,
        round,
        epoch,
        entropy_mode,
        law_card,
        sold_this_round,
        active_price_shift: price_shift,
        active_boom: boom,
        veto_pending,
        customs_decided,
        license_yield: money(license_yield),
        president: if president_is_me { wallet } else { other },
        ..Default::default()
    };
    for _ in 0..barter_offers.min(rules::MAX_BARTER_OFFERS as u16) {
        game.barter_offers.push(BarterOfferRec::default());
    }
    let me = Faction {
        wallet,
        alive,
        cash: money(cash),
        goods,
        influence,
        acted_stamp: if acted { stamp } else { 0 },
        voted_stamp: if voted { stamp } else { 0 },
        vote_sold,
        vote_offer_to: if vote_offer_pending { other } else { wallet },
        roof_armed,
        hard: money(hard),
        insider,
        ..Default::default()
    };
    let menu = legal_actions(&game, &me);
    let text = legal_menu_text(&menu);
    let moves: Vec<String> = menu.iter().map(move_json).collect();
    format!(
        "{{\"text\":{},\"moves\":[{}]}}",
        json_str(&text),
        moves.join(",")
    )
}

/// JSON-объект одного пункта меню. Все значения — wire-имена, числа и
/// булевы: экранировать нужно только текст меню целиком (json_str).
fn move_json(m: &alashi_rules::legal::LegalMove) -> String {
    let (amount_key, amount_min, amount_max) = match m.amount {
        Some((min, max)) => (m.amount_key.to_string(), min.to_string(), max.to_string()),
        None => (String::new(), "null".into(), "null".into()),
    };
    format!(
        "{{\"action\":{},\"service\":{},\"needs_target\":{},\"units_key\":{},\"units_max\":{},\"amount_key\":{},\"amount_min\":{},\"amount_max\":{},\"choice_key\":{},\"choices\":[{}]}}",
        json_str(m.action),
        m.service,
        m.needs_target,
        json_str(m.units_key),
        m.units_max,
        json_str(&amount_key),
        amount_min,
        amount_max,
        json_str(m.choice_key),
        m.choices
            .iter()
            .map(|c| json_str(c))
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// JSON-строка с экранированием кавычек и обратных слэшей.
fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alashi_rules::state::{Faction, Game, Phase};

    #[test]
    fn terms_match_rule_constants() {
        assert_eq!(donkey_fee_units(), DONKEY_RISK_FEE.to_string());
        assert_eq!(donkey_reward_goods(), DONKEY_RISK_REWARD);
        assert_eq!(
            donkey_success_percent() as u16 * DONKEY_RISK_OUTCOMES as u16,
            DONKEY_RISK_SUCCESS_COUNT as u16 * 100
        );
        assert_eq!(donkey_success_percent() as u16 + donkey_empty_percent() as u16, 100);
    }

    #[test]
    fn limits_match_rule_constants() {
        assert_eq!(donkey_max_goods_before_attempt(), u16::MAX - DONKEY_RISK_REWARD);
        assert_eq!(donkey_last_playable_round(), ROUNDS - 1);
    }

    #[test]
    fn every_deck_card_has_a_wire_name() {
        for card in 0..=rules::LAW_AMNESTY {
            assert_ne!(rules::law_wire_name(card), "no_law", "card {card}");
        }
        assert_eq!(rules::law_wire_name(rules::NO_LAW), "no_law");
        assert_eq!(rules::law_wire_name(200), "no_law");
    }

    /// Скалярный вход wasm-функции и структуры ядра дают одно меню:
    /// расхождение = дрейф контракта, а не «другая игра».
    fn assert_wasm_matches_core(
        phase: Phase,
        round: u8,
        epoch: u8,
        law_card: u8,
        me: &Faction,
        president_is_me: bool,
        acted: bool,
        voted: bool,
    ) {
        let mut game = Game {
            phase,
            round,
            epoch,
            law_card,
            sold_this_round: 2,
            active_price_shift: -1,
            active_boom: 1,
            veto_pending: false,
            customs_decided: false,
            license_yield: 0,
            ..Default::default()
        };
        if president_is_me {
            game.president = me.wallet;
        } else {
            game.president = Pubkey::new_from_array([7u8; 32]);
        }
        let phase_name = match phase {
            Phase::Lobby => "lobby",
            Phase::Market => "market",
            Phase::Action => "action",
            Phase::Law => "law",
            Phase::Finished => "finished",
            Phase::Aborted => "aborted",
        };
        let stamp = game.stamp();
        let acted = acted || me.acted_stamp == stamp;
        let voted = voted || me.voted_stamp == stamp;
        let expected = legal_actions(&game, me);
        let raw = legal_actions_json(
            phase_name,
            round,
            epoch,
            0,
            law_card,
            2,
            -1,
            1,
            false,
            president_is_me,
            false,
            "0",
            0,
            me.alive,
            &me.cash.to_string(),
            me.goods,
            me.influence,
            acted,
            voted,
            me.vote_sold,
            me.vote_offer_to != Pubkey::default(),
            me.roof_armed,
            &me.hard.to_string(),
            me.insider,
        );
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        // текст = канонический legal_menu_text
        assert_eq!(parsed["text"], serde_json::json!(legal_menu_text(&expected)));
        // пункты = те же имена в том же порядке, границы совпадают
        let moves = parsed["moves"].as_array().unwrap();
        assert_eq!(moves.len(), expected.len());
        for (m, e) in moves.iter().zip(&expected) {
            assert_eq!(m["action"], serde_json::json!(e.action));
            assert_eq!(m["service"], serde_json::json!(e.service));
            assert_eq!(m["needs_target"], serde_json::json!(e.needs_target));
            assert_eq!(m["units_max"], serde_json::json!(e.units_max));
            let (min, max) = e.amount.unwrap_or((0, 0));
            let (jmin, jmax) = (
                m["amount_min"].as_u64().unwrap_or(0),
                m["amount_max"].as_u64().unwrap_or(0),
            );
            assert_eq!((jmin, jmax), (min, max));
        }
    }

    #[test]
    fn wasm_menu_matches_rules_core() {
        let mut me = Faction {
            alive: true,
            cash: 25 * 1_000_000,
            goods: 7,
            influence: 4,
            ..Default::default()
        };
        assert_wasm_matches_core(Phase::Market, 1, 0, 255, &me, false, false, false);
        assert_wasm_matches_core(Phase::Market, 2, 1, 255, &me, false, false, false);
        assert_wasm_matches_core(Phase::Action, 3, 1, 255, &me, true, false, false);
        // закон: голос уже подан (stamp совпадает в структуре и во флаге),
        // голос продан — меню = только вето президента и сервисные ходы
        me.vote_sold = true;
        me.voted_stamp = (3u16 << 3) | Phase::Law as u16;
        assert_wasm_matches_core(Phase::Law, 3, 1, 3, &me, true, false, true);
        me.alive = false;
        assert_wasm_matches_core(Phase::Action, 4, 1, 255, &me, false, false, false);
    }

    #[test]
    fn unknown_phase_fails_closed() {
        let raw = legal_actions_json(
            "unknown-phase", 1, 0, 0, 255, 0, 0, 0, false, false, false, "0", 0, true,
            "1000000", 5, 0, false, false, false, false, false, "0", false,
        );
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed["moves"].as_array().unwrap().len(), 0);
    }
}
