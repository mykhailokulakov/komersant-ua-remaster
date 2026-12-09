use app::ports::{MessageId, Messages};

const NAME_FIELD: usize = 10;

#[test]
fn each_shipped_players_full_name_fits_the_name_field() {
    let uk = adapter_messages::MessagesUk::new().unwrap();
    let widths: Vec<usize> = ["rmk_score_roman", "rmk_score_viktor", "rmk_score_boris", "rmk_score_vitalii"]
        .map(|id| uk.text(MessageId(id), &[]).unwrap().chars().count())
        .into();
    assert_eq!(widths, [5, 6, 5, 7]);
    assert!(widths.iter().all(|&w| w <= NAME_FIELD));
}
