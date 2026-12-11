//! Source: `typeorm-upstream/lib/exceptions/circular-dependency.exception.ts`.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct CircularDependencyException {
    message: String,
}

impl CircularDependencyException {
    pub fn new(context: Option<&str>) -> Self {
        let ctx = context
            .map(|context| format!(" inside {context}"))
            .unwrap_or_default();
        Self {
            message: format!(
                "A circular dependency has been detected{ctx}. Please, make sure that each side \
                 of a bidirectional relationships are decorated with \"forwardRef()\". Also, try \
                 to eliminate barrel files because they can lead to an unexpected behavior too."
            ),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}
