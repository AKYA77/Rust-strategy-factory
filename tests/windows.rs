use rust_strategy_factory::{
    candles::{self, Timeframe},
    contracts::{Conversion, INITIAL_EQUITY, Profile, Side},
    data::{self, Tick},
    research::{self, Evaluation, Input},
    storage::{Registry, Stage},
    strategies::{EntryPlan, Features, Rule, Strategy},
    tick_engine::{self, Costs},
    validation::Interval,
};
fn input(extra: bool) -> Input {
    let mut ticks = vec![
        Tick {
            timestamp_ms: 0,
            sequence: 0,
            bid: 100000,
            ask: 100010,
        },
        Tick {
            timestamp_ms: 60000,
            sequence: 1,
            bid: 100020,
            ask: 100030,
        },
        Tick {
            timestamp_ms: 120000,
            sequence: 2,
            bid: 100040,
            ask: 100050,
        },
        Tick {
            timestamp_ms: 120000,
            sequence: 3,
            bid: 100050,
            ask: 100060,
        },
        Tick {
            timestamp_ms: 121000,
            sequence: 4,
            bid: 100300,
            ask: 100310,
        },
    ];
    if extra {
        ticks.extend((5..100).map(|i| Tick {
            timestamp_ms: i * 60000,
            sequence: i as u64,
            bid: 90000 + i * 100,
            ask: 90020 + i * 100,
        }));
    }
    let n = ticks.len();
    let ds = data::dataset(
        Profile::synthetic("EURUSD").unwrap(),
        ticks,
        "SYNTHETIC_TEST_ONLY chronological windows",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = ds.manifest.clone();
    Input {
        dataset_paths: vec![],
        dataset: Some(ds),
        manifest,
        conversions: vec![Conversion::usd(); n],
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    }
}
fn strategy() -> Strategy {
    Strategy {
        timeframe: Timeframe::M1,
        entry_timeframe: None,
        context_timeframe: None,
        side: Side::Long,
        stop_ticks: 50,
        long_rule: Rule::AboveMean { window: 2 },
        short_rule: Rule::AboveMean { window: 2 },
        entry: None,
        stop_policy: None,
    }
}
fn run(input: &Input, s: &Strategy, w: &Interval) -> tick_engine::Replay {
    let c = candles::build(input.dataset.as_ref().unwrap(), s.timeframe).unwrap();
    let mut features = Features::new(&c, c.len() * 40).unwrap();
    let m = s.direction_mask(&mut features).unwrap();
    tick_engine::replay_window(
        input.dataset.as_ref().unwrap(),
        &c,
        &m,
        s,
        &Costs::default(),
        &input.conversions,
        w,
        INITIAL_EQUITY,
        None,
    )
    .unwrap()
}
#[test]
fn prior_warmup_is_available_without_pre_window_positions() {
    let i = input(false);
    let s = strategy();
    let r = run(
        &i,
        &s,
        &Interval {
            start_ms: 120000,
            end_exclusive_ms: 122000,
        },
    );
    assert_eq!(r.trades.len(), 1);
    assert_eq!(r.trades[0].entry_event, 3);
    let r = run(
        &i,
        &s,
        &Interval {
            start_ms: 120001,
            end_exclusive_ms: 122000,
        },
    );
    assert!(r.trades.is_empty());
    assert!(r.unresolved.is_none());
    assert_eq!(r.final_marked_micro_usd, 20_000_000);
}
#[test]
fn end_is_exclusive_and_future_quotes_cannot_close_or_change_window_positions() {
    let w = Interval {
        start_ms: 120000,
        end_exclusive_ms: 121000,
    };
    let s = strategy();
    let a = run(&input(false), &s, &w);
    let b = run(&input(true), &s, &w);
    assert!(a.trades.is_empty());
    assert!(a.unresolved.is_some());
    assert_eq!(a.realized_micro_usd, b.realized_micro_usd);
    assert_eq!(a.final_marked_micro_usd, b.final_marked_micro_usd);
    assert_eq!(a.maximum_drawdown_micro_usd, b.maximum_drawdown_micro_usd);
    assert_eq!(
        serde_json::to_value(&a.unresolved).unwrap(),
        serde_json::to_value(&b.unresolved).unwrap()
    );
}
#[test]
fn pending_orders_cannot_be_placed_before_window_or_filled_after_it() {
    let mut s = strategy();
    s.entry = Some(EntryPlan::StopMarket {
        offset_ticks: 30,
        ttl_ms: 60000,
        cancel_on_signal_false: true,
    });
    let a = run(
        &input(false),
        &s,
        &Interval {
            start_ms: 120000,
            end_exclusive_ms: 120001,
        },
    );
    assert!(a.pending_entry.is_some());
    assert!(a.unresolved.is_none());
    assert!(a.trades.is_empty());
    let b = run(
        &input(false),
        &s,
        &Interval {
            start_ms: 120001,
            end_exclusive_ms: 122000,
        },
    );
    assert!(b.pending_entry.is_none());
    assert!(b.entry_receipts.is_empty());
}
#[test]
fn independent_window_uses_parent_dataset_identity_and_cannot_repeat_retuned_holdout() {
    let dir = std::env::temp_dir().join(format!("factory-window-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut registry = Registry::open(&dir.join("state.sqlite")).unwrap();
    let input = input(false);
    let s = strategy();
    let protocol = "frozen-protocol";
    let final_window = Interval {
        start_ms: 120000,
        end_exclusive_ms: 122000,
    };
    registry
        .reserve_holdout(
            &input.manifest.content_hash,
            &final_window,
            protocol,
            &[s.identity().unwrap()],
        )
        .unwrap();
    let training = Evaluation {
        window: Interval {
            start_ms: 0,
            end_exclusive_ms: 120000,
        },
        stage: Stage::TickVerification,
        protocol_hash: protocol.into(),
        starting_equity: INITIAL_EQUITY,
    };
    let train = research::evaluate_window(
        &mut registry,
        &input,
        &s,
        &Costs::default(),
        "code",
        100000,
        &training,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();
    assert_eq!(train.outcome, "rejected");
    let evaluation = Evaluation {
        window: final_window,
        stage: Stage::IndependentValidation,
        protocol_hash: protocol.into(),
        starting_equity: INITIAL_EQUITY,
    };
    let first = research::evaluate_window(
        &mut registry,
        &input,
        &s,
        &Costs::default(),
        "code",
        100000,
        &evaluation,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();
    assert_eq!(
        first.result["tick_replay"]["trades"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let cached = research::evaluate_window(
        &mut registry,
        &input,
        &s,
        &Costs::default(),
        "code",
        100000,
        &evaluation,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();
    assert!(cached.reused);
    let retuned = Costs {
        slippage_pips: 3,
        ..Costs::default()
    };
    assert!(
        research::evaluate_window(
            &mut registry,
            &input,
            &s,
            &retuned,
            "code",
            100000,
            &evaluation,
            INITIAL_EQUITY,
            None,
        )
        .is_err()
    );
    assert!(
        research::evaluate(
            &mut registry,
            &input,
            &s,
            &Costs::default(),
            "code",
            100000,
            INITIAL_EQUITY
        )
        .is_err()
    );
    registry.integrity().unwrap();
    drop(registry);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn valid_future_numeric_overflow_cannot_change_an_earlier_window_or_higher_features() {
    fn history(extra: bool) -> Input {
        let mut ticks = (0..180)
            .flat_map(|i| {
                let phase = i % 40;
                let level = if phase < 20 {
                    0
                } else if phase < 30 {
                    (phase - 19) * 200
                } else {
                    (40 - phase) * 200
                };
                [
                    Tick {
                        timestamp_ms: i * 60000,
                        sequence: (i * 2) as u64,
                        bid: 100000 + level,
                        ask: 100020 + level,
                    },
                    Tick {
                        timestamp_ms: i * 60000 + 1000,
                        sequence: (i * 2 + 1) as u64,
                        bid: 100010 + level,
                        ask: 100030 + level,
                    },
                ]
            })
            .collect::<Vec<_>>();
        if extra {
            for minute in 200..212 {
                ticks.push(Tick {
                    timestamp_ms: minute * 60000,
                    sequence: ticks.len() as u64,
                    bid: 8_000_000_000_000_000_000,
                    ask: 8_000_000_000_000_000_020,
                });
            }
        }
        let n = ticks.len();
        let ds = data::dataset(
            Profile::synthetic("EURUSD").unwrap(),
            ticks,
            "SYNTHETIC_TEST_ONLY future numeric boundary",
            "generated".into(),
            true,
        )
        .unwrap();
        let manifest = ds.manifest.clone();
        Input {
            dataset_paths: vec![],
            dataset: Some(ds),
            manifest,
            conversions: vec![Conversion::usd(); n],
            economic_calendar: None,
            concatenated: false,
            aggregate_provenance: None,
        }
    }
    let base = history(false);
    let future = history(true);
    future.dataset.as_ref().unwrap().verify().unwrap();
    let mut s = strategy();
    s.stop_ticks = 100;
    s.long_rule = Rule::BollingerCross {
        window: 20,
        multiple_bps: 20000,
        upper: true,
    };
    s.short_rule = s.long_rule.clone();
    let all = candles::build(future.dataset.as_ref().unwrap(), Timeframe::M1).unwrap();
    assert!(
        Features::with_context(
            &all,
            100000,
            future.dataset.as_ref().unwrap(),
            Timeframe::M1
        )
        .unwrap()
        .signal(&Rule::BollingerCross {
            window: 20,
            multiple_bps: 20000,
            upper: true,
        })
        .unwrap_err()
        .contains("overflow")
    );
    let window = Interval {
        start_ms: 0,
        end_exclusive_ms: 60 * 60000,
    };
    let dir = std::env::temp_dir().join(format!("factory-feature-window-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut registry = Registry::open(&dir.join("state.sqlite")).unwrap();
    let evaluation = Evaluation {
        window: window.clone(),
        stage: Stage::TickVerification,
        protocol_hash: "causal-feature-regression".into(),
        starting_equity: INITIAL_EQUITY,
    };
    let a = research::evaluate_window(
        &mut registry,
        &base,
        &s,
        &Costs::default(),
        "causal-features",
        100000,
        &evaluation,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();
    let b = research::evaluate_window(
        &mut registry,
        &future,
        &s,
        &Costs::default(),
        "causal-features",
        100000,
        &evaluation,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();
    assert_eq!(a.outcome, "completed");
    assert_eq!(b.outcome, "completed");
    assert_eq!(
        a.result["tick_replay"]["trades"],
        b.result["tick_replay"]["trades"]
    );
    assert_eq!(
        b.result["tick_replay"]["trades"][0]["net_micro_usd"],
        4_998_000
    );
    assert_eq!(a.result["screen"]["signals"], b.result["screen"]["signals"]);
    let rule = Rule::HigherTimeframe {
        timeframe: Timeframe::M5,
        rule: Box::new(Rule::BollingerCross {
            window: 5,
            multiple_bps: 20000,
            upper: true,
        }),
    };
    assert!(
        Features::with_context(
            &all,
            100000,
            future.dataset.as_ref().unwrap(),
            Timeframe::M1
        )
        .unwrap()
        .signal(&rule)
        .is_err()
    );
    let n = all.partition_point(|c| c.available_ms < window.end_exclusive_ms);
    let actual = Features::with_context(
        &all[..n],
        100000,
        future.dataset.as_ref().unwrap(),
        Timeframe::M1,
    )
    .unwrap()
    .signal(&rule)
    .unwrap();
    let prior = candles::build(base.dataset.as_ref().unwrap(), Timeframe::M1).unwrap();
    let expected = Features::with_context(
        &prior[..n],
        100000,
        base.dataset.as_ref().unwrap(),
        Timeframe::M1,
    )
    .unwrap()
    .signal(&rule)
    .unwrap();
    assert_eq!(actual, expected);
    registry.integrity().unwrap();
    drop(registry);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_serialized_masks_fail_validation_without_index_panics() {
    use rust_strategy_factory::indicators::{DirectionMask, Mask};
    let input = input(false);
    let s = strategy();
    let c = candles::build(input.dataset.as_ref().unwrap(), Timeframe::M1).unwrap();
    let window = Interval {
        start_ms: 0,
        end_exclusive_ms: 121001,
    };
    let m = Mask::from_bools(std::iter::once(true));
    let malformed_masks = [
        DirectionMask {
            long: m.clone(),
            short: m.clone(),
            len: 100,
        },
        DirectionMask {
            long: m.clone(),
            short: m,
            len: c.len(),
        },
    ];
    for malformed in malformed_masks {
        assert!(malformed.validate().is_err());
        assert!(
            tick_engine::replay_window(
                input.dataset.as_ref().unwrap(),
                &c,
                &malformed,
                &s,
                &Costs::default(),
                &input.conversions,
                &window,
                INITIAL_EQUITY,
                None,
            )
            .is_err()
        );
    }
}

#[test]
fn daily_entry_one_per_utc_day_across_day_boundary() {
    // M1 candles at exact minute boundaries, straddling the UTC day boundary (86_400_000 ms):
    // ticks 0-5 on day 0 (00:00-00:05), tick 6 on day 1 (00:00 next day).
    // With entry: None, the engine's else-path (tick_engine.rs:690) does market entries;
    // a signal from candle N fires at the tick whose sequence exceeds candle N's
    // publication_sequence. A position closed at tick N sets closed_now, suppressing
    // entry at that same tick; the next tick can then reject or accept.
    //
    // Day-boundary reset is div_euclid(86_400_000) at tick_engine.rs:371-375.
    let ticks = vec![
        Tick {
            timestamp_ms: 0,
            sequence: 0,
            bid: 100_000,
            ask: 100_010,
        }, // day 0, candle 0 opens (close set by next tick)
        Tick {
            timestamp_ms: 60_000,
            sequence: 1,
            bid: 100_100,
            ask: 100_110,
        }, // day 0, candle 0 closes (close=100_100), candle 1 opens
        Tick {
            timestamp_ms: 120_000,
            sequence: 2,
            bid: 100_200,
            ask: 100_210,
        }, // day 0, candle 1 closes (close=100_200); AboveMean(2): 100_200 > mean(100_000,100_100)=100_050 → signal detected at next tick
        Tick {
            timestamp_ms: 180_000,
            sequence: 3,
            bid: 100_400,
            ask: 100_410,
        }, // day 0, candle 2 closes (close=100_400); candle 1's signal → entry accepted, entry_event=3, entry_day=day 0
        Tick {
            timestamp_ms: 240_000,
            sequence: 4,
            bid: 100_600,
            ask: 100_610,
        }, // day 0, candle 3 closes (close=100_600); target (entry~100_410+150=100_560) hit → position closes, closed_now=true suppresses entry
        Tick {
            timestamp_ms: 300_000,
            sequence: 5,
            bid: 100_700,
            ask: 100_710,
        }, // day 0, candle 4 closes (close=100_700); candle 3's signal → same-day rejection (entry_day=day 0)
        Tick {
            timestamp_ms: 86_400_000,
            sequence: 6,
            bid: 100_800,
            ask: 100_810,
        }, // day 1, candle 5 closes (close=100_800); day boundary resets entry_day=None → entry accepted, entry_event=6
        Tick {
            timestamp_ms: 86_460_000,
            sequence: 7,
            bid: 101_000,
            ask: 101_010,
        }, // day 1, candle 6 closes (close=101_000); target (entry~100_840+150=100_990) hit → position closes
    ];

    let ds = data::dataset(
        Profile::synthetic("EURUSD").unwrap(),
        ticks,
        "SYNTHETIC_TEST_ONLY daily entry across day boundary",
        "generated".into(),
        true,
    )
    .unwrap();

    let n = ds.ticks.len();
    let manifest = ds.manifest.clone();
    let input = Input {
        dataset_paths: vec![],
        dataset: Some(ds),
        manifest,
        conversions: vec![Conversion::usd(); n],
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let s = strategy();

    let c = candles::build(input.dataset.as_ref().unwrap(), s.timeframe).unwrap();
    let mut features = Features::new(&c, c.len() * 40).unwrap();
    let m = s.direction_mask(&mut features).unwrap();

    let window = Interval {
        start_ms: 0,
        end_exclusive_ms: 86_400_000 * 2,
    };
    let r = tick_engine::replay_window(
        input.dataset.as_ref().unwrap(),
        &c,
        &m,
        &s,
        &Costs::default(),
        &input.conversions,
        &window,
        INITIAL_EQUITY,
        None,
    )
    .unwrap();

    // Exactly 2 entries: one on day 0, one on day 1
    assert_eq!(
        r.trades.len(),
        2,
        "expected one entry per UTC day, got {}",
        r.trades.len()
    );

    // First trade: day 0 entry (sequence 3), closed by target at tick 4
    assert_eq!(r.trades[0].entry_event, 3);
    assert!(
        r.trades[0].net_micro_usd > 0,
        "day-0 trade should be profitable"
    );

    // Second trade: day 1 entry (sequence 6), after day boundary reset entry_day=None
    assert_eq!(r.trades[1].entry_event, 6);
    assert!(
        r.trades[1].net_micro_usd > 0,
        "day-1 trade should be profitable"
    );

    // Same-day re-entry on day 0 (sequence 5) was rejected
    assert!(
        r.rejections
            .iter()
            .any(|rej| rej.event == 5 && rej.reason.contains("same-day entry not allowed")),
        "expected same-day entry rejection for event 5, got {:?}",
        r.rejections
    );
}
