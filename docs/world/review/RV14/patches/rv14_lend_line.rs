
    // -----------------------------------------------------------------------------------
    // RV14 (review, 2026-12-27): probes of the line of `--lend-most`, put inside the tests
    // module of `crates/gm-server/src/zone/lend.rs` at `8d3d5ac6` for one command (the
    // module's last brace is taken off, these are appended with a brace, and the file is
    // put back by the same command). They print and judge nothing.

    fn rv14_say(run: &Run, what: &str, ids: &[(&str, EntityId)]) {
        let name = |id: &EntityId| {
            ids.iter()
                .find(|(_, i)| i == id)
                .map_or("?".to_string(), |(n, _)| n.to_string())
        };
        let squads: Vec<String> = ids
            .iter()
            .map(|(n, id)| {
                let (r, h) = squad(run, *id);
                format!("{n} {r}+{h}")
            })
            .collect();
        let line: Vec<String> = run.lend_waiting.iter().map(name).collect();
        println!(
            "{what}: squads (recruits+hires) {squads:?}, out {}, the line {line:?}",
            run.lent_out()
        );
    }

    /// A commander whose three slots are its hires', in a valley that lends one squad.
    #[tokio::test]
    async fn rv14_a_commander_with_no_slot_free_and_the_line() {
        let mut run = a_lending_run_with("rv14-hires", &[], Some(1));
        let [a, h, c] =
            [1000.0, 1500.0, 2000.0].map(|x| a_body(&mut run, Vec3::new(x, 3000.0, 40.0)));
        let ids = [("a", a), ("h (three hires)", h), ("c", c)];
        for k in 0..3 {
            let walled = crate::zone::fixtures::walled(&run.world, &run.fixed);
            let hire = CompanionSpec {
                name: format!("Hired {k}"),
                build: run.zone.content.build("blade").unwrap().clone(),
                recruit: false,
                hire: Some(7 + k),
            };
            let got = run.director.add_companion(&mut run.zone, &walled, h, hire);
            println!("hire {k} for h: {}", got.is_some());
        }
        for id in [a, h, c] {
            run.raise_squad(id, Vec::new());
        }
        rv14_say(&run, "arrivals", &ids);
        for round in 0..3 {
            // `a` walks out past the margin (its squad goes), the check, `a` walks back in.
            walk_to(&mut run, a, LINE + LEND_MARGIN + 64.0);
            rv14_say(&run, &format!("round {round}: a out"), &ids);
            run.lend_by_place();
            rv14_say(&run, &format!("round {round}: the check"), &ids);
            run.lend_by_place();
            rv14_say(&run, &format!("round {round}: the next check"), &ids);
            // `c` walks out, so the squad is free again; `a` comes back in.
            walk_to(&mut run, c, LINE + LEND_MARGIN + 64.0);
            run.lend_by_place();
            rv14_say(&run, &format!("round {round}: c out, the check"), &ids);
            walk_to(&mut run, c, 2000.0);
            walk_to(&mut run, a, 1000.0);
            run.lend_by_place();
            run.lend_by_place();
            rv14_say(&run, &format!("round {round}: both back, two checks"), &ids);
        }
    }

    /// Who holds a squad and who is passed over: a commander down outside the margin with
    /// its squad; one down in the line; one whose journey is on its way to another zone (a
    /// ghost) in the line.
    #[tokio::test]
    async fn rv14_the_fallen_and_the_ghost_in_the_line() {
        use crate::zone::practice::tests::a_yard;
        use gm_core::vocab::Mode;
        let mut run = a_lending_run_with("rv14-ghost", &[], Some(1));
        let [a, b, c] =
            [1000.0, 1500.0, 2000.0].map(|x| a_body(&mut run, Vec3::new(x, 3000.0, 40.0)));
        let ids = [("a", a), ("b", b), ("c", c)];
        for id in [a, b, c] {
            run.raise_squad(id, Vec::new());
        }
        rv14_say(&run, "arrivals", &ids);
        // `b`, first in the line, is a ghost: its client has gone on to another zone.
        let (mut yard, in_yard) = a_yard(false, "soldier", Mode::Action, "starter_sword");
        let mut slot = yard.hub_slots.remove(&in_yard).unwrap();
        slot.ghost_since = Some(tokio::time::Instant::now());
        run.hub_slots.insert(b, slot);
        // `a` falls outside the margin with its squad.
        run.zone.player_mut(a).unwrap().mover.mv.origin =
            Vec3::new(LINE + LEND_MARGIN + 500.0, 4000.0, 40.0);
        kill(&mut run, a);
        for k in 0..3 {
            run.lend_by_place();
            rv14_say(&run, &format!("a down past the margin, check {k}"), &ids);
        }
        let (_, at, _) = rise(&mut run, a);
        println!("a got up at {at}: {:?}", run.lending_at(at));
        run.lend_by_place();
        rv14_say(&run, "a up, the check", &ids);
        walk_to(&mut run, a, LINE + LEND_MARGIN + 64.0);
        run.lend_by_place();
        rv14_say(&run, "a out past the margin, the check", &ids);
        run.lend_by_place();
        rv14_say(&run, "the next check", &ids);
    }
}
