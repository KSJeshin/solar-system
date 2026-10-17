pub mod app_state;
pub mod events;

use bevy::prelude::*;
use app_state::AppState;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>();
    }
}
