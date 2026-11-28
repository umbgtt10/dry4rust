// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serge4rust::process::command_outcome::CommandOutcome;
use serge4rust::process::command_runner::CommandRunner;
use serge4rust::process::launch_failure::LaunchFailure;
use std::cell::RefCell;

// The seam the gate is constructed against, faked so its tests can say what
// the tool answers and read back what it was asked.
pub struct FakeCommandRunner {
    available: bool,
    streaming_code: Option<i32>,
    calls: RefCell<Vec<Vec<String>>>,
}

impl FakeCommandRunner {
    pub const fn new() -> Self {
        Self {
            available: true,
            streaming_code: Some(0),
            calls: RefCell::new(Vec::new()),
        }
    }

    pub const fn with_available(mut self, available: bool) -> Self {
        self.available = available;
        self
    }

    pub const fn with_streaming_code(mut self, streaming_code: Option<i32>) -> Self {
        self.streaming_code = streaming_code;
        self
    }

    pub fn calls(&self) -> Vec<Vec<String>> {
        self.calls.borrow().clone()
    }

    fn record(&self, args: &[String]) {
        self.calls.borrow_mut().push(args.to_vec());
    }
}

impl Default for FakeCommandRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandRunner for FakeCommandRunner {
    fn is_available(&self, _binary_name: &str) -> bool {
        self.available
    }

    fn run_streaming(&self, _program: &str, args: &[String]) -> Result<Option<i32>, LaunchFailure> {
        self.record(args);
        Ok(self.streaming_code)
    }

    // A captured run answers with the streaming code too.
    fn run_capturing(
        &self,
        _program: &str,
        args: &[String],
    ) -> Result<CommandOutcome, LaunchFailure> {
        self.record(args);
        Ok(CommandOutcome::new(
            self.streaming_code,
            String::new(),
            String::new(),
        ))
    }
}
