use std::{borrow::Cow, collections::VecDeque, vec::Vec};

/// Command's structure abstraction
pub struct Command {
    /// Programs to be executed
    execution_blocks: VecDeque<ExecutionBlock>,
    /// Execution plane result receivers
    consumers: Option<Vec<String>>,
}

impl Command {
    pub fn execution_block(&mut self) -> Option<ExecutionBlock> {
        self.execution_blocks.pop_front()
    }

    pub fn execution_block_ref(&self) -> Option<&ExecutionBlock> {
        self.execution_blocks.front()
    }

    pub fn consumers(&self) -> Option<&[String]> {
        match &self.consumers {
            Some(segments) => Some(segments),
            None => None,
        }
    }
}

impl From<&str> for Command {
    /// From given command creates an abstraction over its structure
    fn from(input: &str) -> Self {
        let (execution_plane, data_plane) = parse_command_planes(input);

        let execution_blocks = execution_plane
            .into_iter()
            .map(ExecutionBlock::from)
            .collect();

        let consumers =
            data_plane.map(|dp| dp.into_iter().map(|segment| segment.to_string()).collect());

        Self {
            execution_blocks,
            consumers,
        }
    }
}

/// Returns (execution plane segments, data consumers) from given input
fn parse_command_planes(input: &str) -> (Vec<&str>, Option<Vec<&str>>) {
    let (execution_plane, data_plane) = match input.split_once('>') {
        Some((ep, dp)) => (ep, Some(dp)),
        None => (input, None),
    };

    let execution_plane_segments = execution_plane
        .split('|')
        .map(|segment| segment.trim())
        .filter(|segment| !segment.is_empty())
        .collect();

    let data_plane_segments = data_plane.map(|dp| {
        dp.split('>')
            .map(|segment| segment.trim())
            .filter(|segment| !segment.is_empty())
            .collect()
    });

    (execution_plane_segments, data_plane_segments)
}

pub struct ExecutionBlock {
    program: String,
    params: Vec<String>,
}

impl ExecutionBlock {
    /// Returns program name
    pub fn program(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.program.as_str())
    }

    /// Returns params passed in command
    pub fn params(&self) -> Vec<Cow<'_, str>> {
        self.params
            .iter()
            .map(|param| Cow::Borrowed(param.as_str()))
            .collect::<Vec<_>>()
    }
}

impl From<&str> for ExecutionBlock {
    /// Parses given input and returning ExecutionBlock
    fn from(input: &str) -> Self {
        let mut args = input.split_whitespace();

        let program = match args.next() {
            Some(program) => program.to_string(),
            None => "".to_string(),
        };

        let mut params = vec![];

        // For unix-like systems program needs to be passed also as a first param
        if cfg!(unix) {
            params.push(program.clone());
        }

        args.for_each(|arg| params.push(arg.to_string()));

        Self { program, params }
    }
}

#[cfg(test)]
#[path = "parser_tests.rs"]
mod tests;
