use crate::utils::intcode::{growing_memory, IoOperation, VM};
use anyhow::Result;
use aoc_common::Solution;
use itertools::Itertools;

pub struct Day07;

impl Solution for Day07 {
    fn year(&self) -> u32 {
        2019
    }
    fn day(&self) -> u32 {
        7
    }

    fn part1(&self, input: &str) -> Result<String> {
        let memory: Vec<i64> = input
            .trim()
            .split(',')
            .filter_map(|s| s.parse().ok())
            .collect();
        let mut max_signal = 0;
        for phases in (0..5).permutations(5) {
            let mut signal = 0;
            for &phase in &phases {
                let mut vm = VM::new(growing_memory(memory.clone()));
                let mut inputs = vec![phase, signal].into_iter();
                let mut output = 0;
                vm.run_all(|| Ok(inputs.next().unwrap()), |v| {
                    output = v;
                    Ok(())
                })?;
                signal = output;
            }
            max_signal = max_signal.max(signal);
        }
        Ok(max_signal.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let memory: Vec<i64> = input
            .trim()
            .split(',')
            .filter_map(|s| s.parse().ok())
            .collect();
        let mut max_signal = 0;
        for phases in (5..10).permutations(5) {
            // Each amplifier reads its phase once, then one signal per round.
            let mut amplifiers: Vec<_> = phases
                .into_iter()
                .map(|phase| (VM::new(growing_memory(memory.clone())), Some(phase)))
                .collect();

            let mut signal = 0;
            let mut halted = false;
            while !halted {
                for (vm, phase) in &mut amplifiers {
                    let mut inputs = phase.take().into_iter().chain([signal]);
                    halted = vm.run_all_async(|op| {
                        match op {
                            IoOperation::Read(input) => *input = inputs.next(),
                            IoOperation::Write(output) => signal = output,
                        }
                        Ok(())
                    })?;
                }
            }
            max_signal = max_signal.max(signal);
        }
        Ok(max_signal.to_string())
    }
}

aoc_common::aoc_test!(Day07);
