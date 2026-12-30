use magma_app::magma_ecs::component::ComponentsMut;

use crate::{ClosingWindow, Window};

pub fn delete_pending_windows(
    mut closing_windows: ComponentsMut<ClosingWindow>,
    mut windows: ComponentsMut<Window>,
) {
    let closing_window_ids = closing_windows
        .iter()
        .map(|(id, _)| id)
        .collect::<Vec<usize>>();

    for index in closing_window_ids {
        windows.remove(index);
        closing_windows.remove(index);
    }
}
