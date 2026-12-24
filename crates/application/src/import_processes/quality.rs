use crate::quality::QualityReport;

pub(super) fn quality_error_for_row(report: &QualityReport, row_index: usize) -> Option<String> {
    report
        .records
        .iter()
        .find(|record| record.row_index == row_index)
        .and_then(|record| record.issues.first())
        .map(|issue| format!("{}: {}", issue.code, issue.message))
}
