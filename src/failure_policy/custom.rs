use super::{FailurePolicy, Rule};
use std::borrow::Cow;

pub(super) struct CustomPolicy(pub Cow<'static, [Rule]>);

impl FailurePolicy for CustomPolicy {
    fn read_plain_stdout(&self) -> bool {
        true
    }

    fn rules(&self) -> &[Rule] {
        &self.0
    }
}
