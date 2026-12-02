//! Ports owned by `app` (docs/architecture.md section 4). `RandomSource` is in `random`.
pub mod clock;
pub mod high_scores;
pub mod input;
pub mod log;
pub mod messages;
pub mod presenter;
pub mod random;
pub mod speaker;

pub use clock::{Clock, Timestamp};
pub use high_scores::{HighScoreRepository, SaveProblem, ScoreProblem};
pub use input::{command_key, is_line_char, wait_for_key, CrtLine, Key, PlayerInput, NO_LIMIT};
pub use log::{CheckEnd, GameEnd, GameLog, NoLog, Note};
pub use messages::{MessageError, MessageId, Messages, Param, MONEY_ENDING};
pub use presenter::{Line, MarketColumn, MarketRow, Panel, Piece, Presenter, RaceLane, ScoreLine, SoundCue, View, MONTH_NAMES, WEEKDAY_NAMES};
pub use presenter::{SOUND_OFF_NOTE, SOUND_ON_NOTE, SPEED_HIGH_NOTE, SPEED_NORMAL_NOTE};
pub use random::RandomSource;
pub use speaker::Speaker;
