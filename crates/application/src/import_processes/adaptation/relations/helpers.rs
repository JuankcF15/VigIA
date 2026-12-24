use domain::RawSecopProcess;

use crate::adapt_process::AdapterError;

use super::normalization::clean;

pub(super) fn required_process_id(process: &RawSecopProcess) -> Result<String, AdapterError> {
    clean(process.id_del_proceso.as_deref())
        .map(str::to_owned)
        .ok_or_else(|| AdapterError::MissingField("id_del_proceso".to_owned()))
}

pub(super) fn first_text(values: &[Option<&str>]) -> Option<String> {
    values
        .iter()
        .find_map(|value| clean(*value).map(str::to_owned))
}
