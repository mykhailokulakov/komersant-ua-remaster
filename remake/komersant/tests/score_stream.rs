//! UC6: `ComputeScore` on the real start state of seed 12345678h (draw 1, then `init_random_game_data(1)`) gives the BC the stand
//! recorded after the first tick: DS:44DA = 84 2e 60 a5 8b 72 (`spec/stand/runs/bank-seed-78563412-aligned/expect.tsv`, dumps 4
//! to 8). The first tick runs for player N = 1 with no money lent or owed, play time 0 and `year_number` 0.
use adapter_random::OriginalRandom;
use domain::bank::Accounts;
use domain::high_scores::compute_score;
use domain::rolls::Rolls;
use domain::start::init_random_game_data;

#[test]
fn first_tick_bc_is_the_recorded_one() {
    let mut g = OriginalRandom::new(0x1234_5678);
    g.random_real(); // 1: the welcome box
    let mut s = init_random_game_data(1, &mut g).unwrap();
    let score = compute_score(&mut s.players[0], &Accounts::default(), &s.market, &mut 0, 0).unwrap();
    assert_eq!(s.players[0].rating.to_bytes(), [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72]);
    assert_eq!(score, 206); // rtl_emu.py chain on S = 118232 (PR-106)
}
