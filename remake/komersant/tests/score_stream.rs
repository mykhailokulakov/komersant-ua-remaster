use adapter_random::OriginalRandom;
use domain::bank::Accounts;
use domain::high_scores::compute_score;
use domain::rolls::Rolls;
use domain::start::init_random_game_data;

#[test]
fn first_tick_bc_is_the_recorded_one() {
    let mut g = OriginalRandom::new(0x1234_5678);
    g.random_real();
    let mut s = init_random_game_data(1, &mut g).unwrap();
    let score = compute_score(&mut s.players[0], &Accounts::default(), &s.market, &mut 0, 0).unwrap();
    assert_eq!(s.players[0].rating.to_bytes(), [0x84, 0x2e, 0x60, 0xa5, 0x8b, 0x72]);
    assert_eq!(score, 206);
}
