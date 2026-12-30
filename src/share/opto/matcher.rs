/*
 * Port of OpenJDK 25 HotSpot opto/matcher (Bottom-Up Rewrite System instruction selector)
 * (share/opto/matcher.hpp / matcher.cpp)
 */

use super::optoreg::OptoReg;

/// Port of HotSpot C2 `Matcher`.
#[derive(Clone, Debug, Default)]
pub struct Matcher {
    pub in_arg_limit_per_call: usize,
    pub out_arg_limit_per_call: usize,
    pub return_reg: Option<OptoReg>,
}

impl Matcher {
    pub fn new() -> Self {
        Self::default()
    }
}
