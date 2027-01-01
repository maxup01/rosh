use super::*;

#[test]
fn test_command_from_str_basic_pipe() {
    let input = "ls -la | grep rust";
    // Must be mut to use execution_block()
    let mut cmd = Command::from(input);

    // Verify segments using the new pop method
    let first = cmd.execution_block().expect("Should have first block");
    assert_eq!(first.program(), "ls");
        
    let second = cmd.execution_block().expect("Should have second block");
    assert_eq!(second.program(), "grep");

    // After popping two, it should be empty
    assert!(cmd.execution_block().is_none());
        
    assert!(cmd.consumers().is_none());
}

#[test]
fn test_command_from_str_with_consumers() {
    let input = "cat data.txt | sort > output.txt > backup.txt";
    let mut cmd = Command::from(input);

    // Check first block
    let first = cmd.execution_block().expect("Should have cat");
    assert_eq!(first.program(), "cat");

    // Verify consumers (getters usually don't consume/pop)
    let consumers = cmd.consumers().expect("Should have consumers");
    assert_eq!(consumers.len(), 2);
    assert_eq!(consumers[0], "output.txt");
    assert_eq!(consumers[1], "backup.txt");
}

#[test]
fn test_command_from_str_single_command_no_extras() {
    let input = "whoami";
    let mut cmd = Command::from(input);

    let block = cmd.execution_block().expect("Should exist");
    assert_eq!(block.program(), "whoami");
    assert!(cmd.execution_block().is_none());
    assert!(cmd.consumers().is_none());
}

#[test]
fn test_command_reference_vs_consumption() {
    let input = "ls | grep rust | wc -l";
    let cmd = Command::from(input);

    // 1. Test Reference (Inspection)
    // We look at the front multiple times; it should always be "ls"
    let ref1 = cmd.execution_block_ref().expect("Should have front");
    assert_eq!(ref1.program(), "ls");

    let ref2 = cmd.execution_block_ref().expect("Should still have front");
    assert_eq!(ref2.program(), "ls"); 
    
    assert_eq!(cmd.execution_blocks.len(), 3);
}

#[cfg(unix)]
#[test]
fn test_execution_block_params_handling_for_unix_like_systems() {
    let input = "grep -i rust";
    let block = ExecutionBlock::from(input);

    assert_eq!(block.program(), "grep");
        
    let params = block.params();
    assert_eq!(params.len(), 3);
    assert_eq!(params[0], "grep"); // argv[0] is program name
    assert_eq!(params[1], "-i");
    assert_eq!(params[2], "rust");
}

#[cfg(windows)]
#[test]
fn test_execution_block_params_handling_for_windows() {
    let input = "grep -i rust";
    let block = ExecutionBlock::from(input);

    assert_eq!(block.program(), "grep");

    let params = block.params();
    assert_eq!(params.len(), 2);
    assert_eq!(params[0], "-i");
    assert_eq!(params[1], "rust");
}

#[test]
fn test_parse_command_planes_full_pipeline() {
    let input = "init | process --fast > log.txt > /dev/null";
    let (execution, data) = parse_command_planes(input);

    assert_eq!(execution, vec!["init", "process --fast"]);
    assert_eq!(data, Some(vec!["log.txt", "/dev/null"]));
}

#[test]
fn test_command_empty_input() {
    let input = "   ";
    let mut cmd = Command::from(input);

    assert!(cmd.execution_block().is_none());
    assert!(cmd.consumers().is_none());
}

#[test]
fn test_command_only_data_plane() {
    let input = "> /dev/null";
    let mut cmd = Command::from(input);

    assert!(cmd.execution_block().is_none());
    let consumers = cmd.consumers().expect("Should have consumers");
    assert_eq!(consumers[0], "/dev/null");
}

#[test]
fn test_trailing_pipe_handling() {
    let input = "ls | ";
    let (execution, _) = parse_command_planes(input);
        
    assert_eq!(execution.len(), 1);
    assert_eq!(execution[0], "ls");
}

#[test]
fn test_vecdeque_order_preservation() {
    let input = "step1 | step2 | step3";
    let mut cmd = Command::from(input);
        
    assert_eq!(cmd.execution_block().unwrap().program(), "step1");
    assert_eq!(cmd.execution_block().unwrap().program(), "step2");
    assert_eq!(cmd.execution_block().unwrap().program(), "step3");
}
