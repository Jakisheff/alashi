//! Меню легальных действий фракции: единственный источник списка
//! допустимых ходов с границами параметров для LLM-агентов и CLI.
//!
//! Условия зеркалируют проверки `actions.rs` построчно (там канон
//! порядка проверок): меню не обещает ход, который отклонит ядро,
//! и не прячет ход, который ядро примёт. Границы вычисляются из тех
//! же формул (compute_purchase, influence-кап), что и в ядре.
//!
//! Не входят самодостаточно не выводимые ходы: `barter_accept` и
//! `accept_vote_offer` требуют состояния контрагента (его товара/
//! офера) — их валидирует арена/программа на входе. `pass` входит
//! всегда: бездействие легально в любой фазе решений.
//!
//! Деньги в меню — минорные единицы (1M = 1 alashi), как во всём
//! wire-протоколе: модель видит кэш в тех же единицах, что и границы.

use crate::constants::*;
use crate::logic::market_price;
use crate::state::{Faction, Game, Phase};
use anchor_lang::prelude::Pubkey;

/// Один легальный сейчас ход с wire-границами параметров.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LegalMove {
    /// Wire-имя действия (совпадает с ареною и agent_cli).
    pub action: &'static str,
    /// Сервисный ход: не сжигает основное действие фазы.
    pub service: bool,
    /// Нужен адресат: `"to":IDX` (индекс чужой фракции).
    pub needs_target: bool,
    /// Имя параметра-количества ("units"/"goods"); "" = параметра нет.
    pub units_key: &'static str,
    /// Потолок параметра-количества (включительно).
    pub units_max: u16,
    /// Имя числового параметра ("amount"/"price"); "" = параметра нет.
    pub amount_key: &'static str,
    /// Границы числового параметра в минорных единицах (включительно).
    pub amount: Option<(u64, u64)>,
    /// Имя перечисления ("choice"/"tight"); "" = параметра нет.
    pub choice_key: &'static str,
    /// Допустимые wire-значения перечисления.
    pub choices: &'static [&'static str],
}

impl LegalMove {
    /// Основной ход (сжигает действие фазы), без параметров.
    const fn main(action: &'static str) -> Self {
        LegalMove {
            action,
            service: false,
            needs_target: false,
            units_key: "",
            units_max: 0,
            amount_key: "",
            amount: None,
            choice_key: "",
            choices: &[],
        }
    }

    /// Сервисный ход (не сжигает действие фазы).
    const fn service(action: &'static str) -> Self {
        LegalMove {
            service: true,
            ..Self::main(action)
        }
    }
}

/// Сколько юнитов покупки хватает на кэш (тот же ряд цен, что
/// `compute_purchase`: каждый следующий юнит дешевле на шаг счётчика).
pub fn max_affordable_units(sold: u16, price_shift: i8, boom: u8, cash: u64) -> u16 {
    let mut total = 0u64;
    let mut units = 0u16;
    let mut s = sold;
    loop {
        let price = market_price(s, price_shift, boom);
        if units == u16::MAX || total.saturating_add(price) > cash {
            break;
        }
        total += price;
        s = s.saturating_sub(1);
        units += 1;
    }
    units
}

/// Меню легальных ходов фракции `me` в текущем состоянии `game`.
/// Порядок пунктов: основные ходы фазы, затем сервисные, `pass` последним.
pub fn legal_actions(game: &Game, me: &Faction) -> Vec<LegalMove> {
    let mut menu = Vec::new();
    let stamp = game.stamp();
    let epoch90s = has_90s_rules(game.epoch);
    match game.phase {
        Phase::Market => {
            // sell/sell_credit (actions::sell): фаза, жив, не действовал,
            // units 1..=goods.
            if me.alive && me.acted_stamp != stamp && me.goods > 0 {
                let mut sell = LegalMove::main("sell");
                sell.units_key = "units";
                sell.units_max = me.goods;
                menu.push(sell);
                if epoch90s {
                    let mut credit = LegalMove::main("sell_credit");
                    credit.units_key = "units";
                    credit.units_max = me.goods;
                    menu.push(credit);
                }
            }
            // buy (actions::buy): фаза, жив, не действовал, gross <= cash.
            if me.alive && me.acted_stamp != stamp {
                let max =
                    max_affordable_units(game.sold_this_round, game.active_price_shift, game.active_boom, me.cash);
                if max > 0 {
                    let mut buy = LegalMove::main("buy");
                    buy.units_key = "units";
                    buy.units_max = max;
                    menu.push(buy);
                }
            }
            // barter_propose: 90-е, фаза, goods 1..=me.goods, лимит оферов.
            // actions::barter_propose цену не проверяет — границы 0..∞.
            if epoch90s && me.goods > 0 && game.barter_offers.len() < MAX_BARTER_OFFERS {
                let mut barter = LegalMove::service("barter_propose");
                barter.needs_target = true;
                barter.units_key = "goods";
                barter.units_max = me.goods;
                barter.amount_key = "price";
                barter.amount = Some((0, u64::MAX));
                menu.push(barter);
            }
        }
        Phase::Action => {
            // produce: фаза, жив, не действовал.
            if me.alive && me.acted_stamp != stamp {
                menu.push(LegalMove::main("produce"));
            }
            // donkey (эпохи 0/1): фаза, жив, не действовал, cash >= цена.
            if game.epoch != EPOCH_DONKEY_RISK
                && me.alive
                && me.acted_stamp != stamp
                && me.cash >= DONKEY_PRICE * PESO
            {
                menu.push(LegalMove::main("donkey"));
            }
            // donkey_risk (эпоха 2): VRF-режим, раунд не последний,
            // жив, не действовал, cash >= fee, товар не переполнится.
            if game.epoch == EPOCH_DONKEY_RISK
                && game.entropy_mode == ENTROPY_SWITCHBOARD
                && game.round < ROUNDS
                && me.alive
                && me.acted_stamp != stamp
                && me.cash >= DONKEY_RISK_FEE
                && me.goods <= u16::MAX - DONKEY_RISK_REWARD
            {
                menu.push(LegalMove::main("donkey_risk"));
            }
            // shuttle: 90-е, фаза, жив, не действовал.
            if epoch90s && me.alive && me.acted_stamp != stamp {
                menu.push(LegalMove::main("shuttle"));
            }
            // bribe: фаза, жив, не действовал, gain >= 1, cash,
            // influence-кап. Границы: amount в [BRIBE_PRICE, min(cash,
            // room*BRIBE_PRICE)] — ход на любой границе проходит ядро.
            if me.alive && me.acted_stamp != stamp {
                let room = (MAX_INFLUENCE.saturating_sub(me.influence)) as u64;
                if room > 0 {
                    let max = me.cash.min(room * BRIBE_PRICE);
                    if max >= BRIBE_PRICE {
                        let mut bribe = LegalMove::main("bribe");
                        bribe.needs_target = true;
                        bribe.amount_key = "amount";
                        bribe.amount = Some((BRIBE_PRICE, max));
                        menu.push(bribe);
                    }
                }
            }
            // roof: 90-е, фаза, не вооружён, цена = 20% кэша > 0.
            // (actions::roof живость и acted_stamp не проверяет.)
            if epoch90s && !me.roof_armed && me.cash * ROOF_NUM / ROOF_DEN > 0 {
                let mut roof = LegalMove::main("roof");
                roof.needs_target = true;
                menu.push(roof);
            }
            // bid_license: 90-е, слепой аукцион r4, amount 1..=cash.
            // Эскроу ставки, ход не сжигает.
            if epoch90s && game.round == AUCTION_ROUND && me.cash > 0 {
                let mut bid = LegalMove::service("bid_license");
                bid.amount_key = "amount";
                bid.amount = Some((1, me.cash));
                menu.push(bid);
            }
            // customs: 90-е, фаза, не решено, только президент.
            if epoch90s && !game.customs_decided && game.president == me.wallet {
                let mut customs = LegalMove::service("customs");
                customs.choice_key = "tight";
                customs.choices = &["true", "false"];
                menu.push(customs);
            }
        }
        Phase::Law => {
            // vote: фаза, жив, карта вскрыта, не голосовал.
            if me.alive && game.law_card != NO_LAW && me.voted_stamp != stamp {
                let mut vote = LegalMove::main("vote");
                vote.choice_key = "choice";
                vote.choices = &["yes", "no", "abstain"];
                menu.push(vote);
            }
            // veto: фаза, карта вскрыта, президент, вето не висит.
            if game.law_card != NO_LAW && game.president == me.wallet && !game.veto_pending {
                menu.push(LegalMove::main("veto"));
            }
            // offer_vote: 90-е, фаза, голос не продан, офера нет,
            // price >= 1 (actions::offer_vote: price == 0 → отказ).
            if epoch90s && !me.vote_sold && me.vote_offer_to == Pubkey::default() {
                let mut offer = LegalMove::service("offer_vote");
                offer.needs_target = true;
                offer.amount_key = "price";
                offer.amount = Some((1, u64::MAX));
                menu.push(offer);
            }
        }
        _ => {}
    }
    // buy_hard/sell_hard (actions::exchange): 90-е, любая фаза решений,
    // спред не должен съесть всё (got > 0).
    if epoch90s && matches!(game.phase, Phase::Market | Phase::Action | Phase::Law) {
        if me.cash * EXCHANGE_NUM / EXCHANGE_DEN > 0 {
            menu.push(LegalMove::service("buy_hard"));
        }
        if me.hard * EXCHANGE_NUM / EXCHANGE_DEN > 0 {
            menu.push(LegalMove::service("sell_hard"));
        }
    }
    // inspect_license: 90-е, доходность назначена, фаза решений,
    // инсайд не куплен, cash >= 5M. Ход не сжигает.
    if epoch90s
        && game.license_yield != 0
        && matches!(game.phase, Phase::Market | Phase::Action | Phase::Law)
        && !me.insider
        && me.cash >= LICENSE_INSIGHT_PRICE
    {
        menu.push(LegalMove::service("inspect_license"));
    }
    // pass: бездействие легально всегда в фазах решений.
    if matches!(game.phase, Phase::Market | Phase::Action | Phase::Law) {
        menu.push(LegalMove::service("pass"));
    }
    menu
}

/// Компактная текстовая строка меню для промпта LLM (одна строка,
/// wire-имена и точные числа в минорных единицах). Канон форматирования:
/// арена кладёт её в state как `legal_text`, боты — в промпт.
pub fn legal_menu_text(menu: &[LegalMove]) -> String {
    menu.iter()
        .map(|m| {
            let mut parts: Vec<String> = Vec::new();
            if m.needs_target {
                parts.push("\"to\":IDX".into());
            }
            if !m.units_key.is_empty() && m.units_max > 0 {
                parts.push(format!("\"{}\":1..={}", m.units_key, m.units_max));
            }
            if let Some((min, max)) = m.amount {
                if min == max {
                    parts.push(format!("\"{}\":{}", m.amount_key, min));
                } else if max == u64::MAX {
                    parts.push(format!("\"{}\":{}..", m.amount_key, min));
                } else {
                    parts.push(format!("\"{}\":{}..={}", m.amount_key, min, max));
                }
            }
            if !m.choices.is_empty() {
                parts.push(format!(
                    "\"{}\":\"{}\"",
                    m.choice_key,
                    m.choices.join("|")
                ));
            }
            let suffix = if m.service { " (без хода)" } else { "" };
            if parts.is_empty() {
                format!("{}{}", m.action, suffix)
            } else {
                format!("{} {{{}}}{}", m.action, parts.join(","), suffix)
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions;
    use crate::logic::compute_purchase;
    use crate::state::VoteChoice;

    fn game(phase: Phase, round: u8, epoch: u8) -> Game {
        Game {
            phase,
            round,
            epoch,
            ..Default::default()
        }
    }

    fn faction(cash: u64, goods: u16) -> Faction {
        Faction {
            cash,
            goods,
            alive: true,
            ..Default::default()
        }
    }

    fn names(menu: &[LegalMove]) -> Vec<&'static str> {
        menu.iter().map(|m| m.action).collect()
    }

    #[test]
    fn market_menu_respects_goods_cash_and_stamp() {
        let g = game(Phase::Market, 1, EPOCH_CLASSIC);
        let f = faction(25 * PESO, 7);
        let menu = legal_actions(&g, &f);
        assert_eq!(names(&menu), vec!["sell", "buy", "pass"]);
        assert_eq!(menu[0].units_max, 7);
        // 12M + 10M = 22M <= 25M, третий юнит уже не по карману
        assert_eq!(menu[1].units_max, 2);
        let mut acted = f.clone();
        acted.acted_stamp = g.stamp();
        assert_eq!(names(&legal_actions(&g, &acted)), vec!["pass"]);
    }

    #[test]
    fn law_menu_excludes_voted_and_keeps_veto_for_president() {
        let mut g = game(Phase::Law, 2, EPOCH_CLASSIC);
        g.law_card = 3;
        let mut f = faction(0, 0);
        f.wallet = Pubkey::new_unique();
        g.president = f.wallet;
        assert_eq!(names(&legal_actions(&g, &f)), vec!["vote", "veto", "pass"]);
        let mut voted = f.clone();
        voted.voted_stamp = g.stamp();
        assert_eq!(names(&legal_actions(&g, &voted)), vec!["veto", "pass"]);
        let mut pending = g.clone();
        pending.veto_pending = true;
        assert_eq!(names(&legal_actions(&pending, &voted)), vec!["pass"]);
        let mut no_law = g.clone();
        no_law.law_card = NO_LAW;
        assert_eq!(names(&legal_actions(&no_law, &f)), vec!["pass"]);
    }

    #[test]
    fn bribe_bounds_follow_cash_and_influence_cap() {
        let g = game(Phase::Action, 2, EPOCH_CLASSIC);
        let mut f = faction(20 * PESO, 0);
        f.influence = MAX_INFLUENCE - 2;
        let menu = legal_actions(&g, &f);
        let bribe = menu.iter().find(|m| m.action == "bribe").unwrap();
        assert_eq!(bribe.amount, Some((BRIBE_PRICE, 10 * PESO)));
        f.influence = MAX_INFLUENCE;
        assert!(!names(&legal_actions(&g, &f)).contains(&"bribe"));
    }

    #[test]
    fn epoch2_swaps_donkey_for_paid_risk() {
        let mut g = game(Phase::Action, 2, EPOCH_DONKEY_RISK);
        g.entropy_mode = ENTROPY_SWITCHBOARD;
        let f = faction(6 * PESO, 3);
        let menu = legal_actions(&g, &f);
        assert!(names(&menu).contains(&"donkey_risk"));
        assert!(!names(&menu).contains(&"donkey"));
        // последняя round: Market-фазы для выкупа приза уже не будет
        let mut last = g.clone();
        last.round = ROUNDS;
        assert!(!names(&legal_actions(&last, &f)).contains(&"donkey_risk"));
    }

    #[test]
    fn service_ops_do_not_burn_the_phase_action() {
        let g = game(Phase::Market, 2, EPOCH_90S);
        let mut acted = faction(20 * PESO, 5);
        acted.acted_stamp = g.stamp();
        let menu = legal_actions(&g, &acted);
        assert!(!names(&menu).contains(&"sell"));
        assert!(!names(&menu).contains(&"buy"));
        // обмен валютчика и бартер живут после основного хода
        assert!(names(&menu).contains(&"buy_hard"));
        assert!(names(&menu).contains(&"barter_propose"));
        assert!(menu.iter().find(|m| m.action == "barter_propose").unwrap().service);
    }

    #[test]
    fn bid_license_appears_only_in_auction_round() {
        let mut g = game(Phase::Action, AUCTION_ROUND, EPOCH_90S);
        let f = faction(30 * PESO, 0);
        let menu = legal_actions(&g, &f);
        let bid = menu.iter().find(|m| m.action == "bid_license").unwrap();
        assert_eq!(bid.amount, Some((1, 30 * PESO)));
        g.round = AUCTION_ROUND + 1;
        assert!(!names(&legal_actions(&g, &f)).contains(&"bid_license"));
    }

    #[test]
    fn dead_faction_loses_main_actions_but_keeps_canonical_services() {
        let g = game(Phase::Action, 2, EPOCH_90S);
        let mut f = faction(30 * PESO, 5);
        f.alive = false;
        let menu = legal_actions(&g, &f);
        // produce/donkey/shuttle/bribe требуют живости
        for dead_main in ["produce", "donkey", "shuttle", "bribe"] {
            assert!(!names(&menu).contains(&dead_main), "{dead_main} must be gone");
        }
        // roof/exchange/barter живость в ядре не проверяют — канон
        assert!(names(&menu).contains(&"roof"));
        assert!(names(&menu).contains(&"buy_hard"));
    }

    #[test]
    fn buy_ceiling_matches_purchase_cost() {
        for cash in [0u64, 1, 5 * PESO, 25 * PESO, 100 * PESO] {
            let max = max_affordable_units(0, 0, 0, cash);
            if max > 0 && max < u16::MAX {
                assert!(compute_purchase(max, 0, 0, 0).gross <= cash, "cash {cash}");
                assert!(compute_purchase(max + 1, 0, 0, 0).gross > cash, "cash {cash}");
            }
        }
    }

    /// Пожарный тест против дрейфа: ход на границах меню обязан
    /// проходить канонические проверки actions.rs. Если меню обещает
    /// лишнее или зажимает границы — тест падает здесь, а не в партии.
    #[test]
    fn menu_bounds_pass_canonical_checks() {
        // --- классика: рынок ---
        let mut g = game(Phase::Market, 1, EPOCH_CLASSIC);
        let mut f = faction(25 * PESO, 7);
        for m in legal_actions(&g, &f) {
            match m.action {
                "sell" => {
                    let (mut g2, mut f2) = (g.clone(), f.clone());
                    assert!(actions::sell(&mut g2, &mut f2, m.units_max, false).is_ok());
                }
                "buy" => {
                    let (mut g2, mut f2) = (g.clone(), f.clone());
                    assert!(actions::buy(&mut g2, &mut f2, m.units_max).is_ok());
                }
                _ => {}
            }
        }
        // --- классика: действие ---
        g = game(Phase::Action, 2, EPOCH_CLASSIC);
        f = faction(30 * PESO, 5);
        f.influence = 10;
        let mut target = faction(0, 0);
        target.wallet = Pubkey::new_unique();
        for m in legal_actions(&g, &f) {
            match m.action {
                "produce" => assert!(actions::produce(&g, &mut f.clone()).is_ok()),
                "donkey" => assert!(actions::donkey(&g, &mut f.clone()).is_ok()),
                "bribe" => {
                    let (min, max) = m.amount.unwrap();
                    assert!(actions::bribe(&g, &mut f.clone(), &mut target.clone(), min).is_ok());
                    assert!(actions::bribe(&g, &mut f.clone(), &mut target.clone(), max).is_ok());
                }
                _ => {}
            }
        }
        // --- закон: голос и вето президента ---
        g = game(Phase::Law, 2, EPOCH_CLASSIC);
        g.law_card = 3;
        f.wallet = Pubkey::new_unique();
        g.president = f.wallet;
        for m in legal_actions(&g, &f) {
            match m.action {
                "vote" => {
                    for c in ["yes", "no", "abstain"] {
                        let choice = match c {
                            "yes" => VoteChoice::Yes,
                            "no" => VoteChoice::No,
                            _ => VoteChoice::Abstain,
                        };
                        assert!(actions::vote(&g, &mut f.clone(), choice).is_ok());
                    }
                }
                "veto" => assert!(actions::veto(&mut g.clone(), &mut f.clone()).is_ok()),
                _ => {}
            }
        }
        // --- 90-е: сервисные ходы на границах ---
        g = game(Phase::Market, 2, EPOCH_90S);
        f = faction(20 * PESO, 5);
        for m in legal_actions(&g, &f) {
            match m.action {
                "sell_credit" => {
                    let (mut g2, mut f2) = (g.clone(), f.clone());
                    assert!(actions::sell(&mut g2, &mut f2, m.units_max, true).is_ok());
                }
                "barter_propose" => {
                    let (mut g2, f2) = (g.clone(), f.clone());
                    assert!(
                        actions::barter_propose(&mut g2, &f2, None, m.units_max, 1).is_ok()
                    );
                }
                "buy_hard" => assert!(actions::exchange(&g, &mut f.clone(), true).is_ok()),
                _ => {}
            }
        }
        // offer_vote на нижней границе цены
        g = game(Phase::Law, 2, EPOCH_90S);
        g.law_card = 3;
        f = faction(5 * PESO, 0);
        let buyer = Pubkey::new_unique();
        assert!(
            actions::offer_vote(&g, &mut f.clone(), buyer, 10 * PESO, 1).is_ok(),
            "минимальная цена из меню должна проходить"
        );
        // inspect_license на пороге кэша
        g = game(Phase::Action, 2, EPOCH_90S);
        g.license_yield = 30 * PESO;
        f = faction(LICENSE_INSIGHT_PRICE, 0);
        assert!(actions::inspect_license(&g, &mut f.clone()).is_ok());
        // customs президенту
        g = game(Phase::Action, 2, EPOCH_90S);
        f.wallet = Pubkey::new_unique();
        g.president = f.wallet;
        assert!(actions::set_customs(&mut g.clone(), &f, true).is_ok());
    }

    #[test]
    fn menu_text_is_compact_and_exact() {
        let mut g = game(Phase::Law, 2, EPOCH_CLASSIC);
        g.law_card = 3;
        let mut f = faction(0, 0);
        f.wallet = Pubkey::new_unique();
        g.president = f.wallet;
        let text = legal_menu_text(&legal_actions(&g, &f));
        assert_eq!(text, "vote {\"choice\":\"yes|no|abstain\"}; veto; pass (без хода)");
    }
}
