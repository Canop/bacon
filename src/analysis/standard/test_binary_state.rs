use crate::*;

/// What is known of the test binary whose output is being analyzed
#[derive(Debug, Default)]
pub(super) struct TestBinaryState {
    /// whether cargo reported its failure
    failed: bool,
    /// whether the test which crashed it is known
    crashed_test_named: bool,
}

/// Each `on_…` method updates the state and gives the type of the line
impl TestBinaryState {
    pub(super) fn on_start(&mut self) -> LineType {
        self.failed = false;
        self.crashed_test_named = false;
        LineType::SectionEnd
    }
    /// Handle a line naming the test which crashed the binary
    pub(super) fn on_test_crash(&mut self) -> LineType {
        self.crashed_test_named = true;
        LineType::Title(Kind::TestFail)
    }
    pub(super) fn on_cargo_test_failed(&mut self) -> LineType {
        self.failed = true;
        // this stderr line may come amid the test outputs read on stdout
        LineType::Garbage
    }
    /// Give the type of the line explaining how cargo's test binary ended:
    /// a failure title when it's the only information about the failure
    pub(super) fn on_process_end(&mut self) -> LineType {
        if std::mem::take(&mut self.failed) && !self.crashed_test_named {
            LineType::Title(Kind::TestFail)
        } else {
            LineType::Normal
        }
    }
}
