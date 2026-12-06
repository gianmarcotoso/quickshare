use crate::{
    app::state::AppState, core::action_error::ActionError,
    features::uploads::actions::finish_batch::finish_batch,
};

pub async fn close_all_batches(state: &AppState) -> Result<(), ActionError> {
    let mut result = Ok(());

    for batch in state.batches().drain() {
        if let Err(error) = finish_batch(&batch).await {
            tracing::error!(folder = %batch.directory().display(), "cannot close the batch log");
            result = Err(error);
        }
    }

    result
}
