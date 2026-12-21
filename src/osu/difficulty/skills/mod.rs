use crate::any::difficulty::skills::skill::Skill;
use crate::model::mods::GameMods;
use crate::util::difficulty::logistic;

use self::{aim::Aim, flashlight::Flashlight, reading::Reading, speed::Speed};

use super::{object::OsuDifficultyObject, scaling_factor::ScalingFactor};

pub mod aim;
pub mod flashlight;
pub mod reading;
pub mod speed;

pub struct OsuSkills {
    pub aim: Aim,
    pub aim_no_sliders: Aim,
    pub speed: Speed,
    pub flashlight: Flashlight,
    pub reading: Reading,
}

impl OsuSkills {
    pub fn new(
        mods: &GameMods,
        scaling_factor: &ScalingFactor,
        great_hit_window: f64,
        time_preempt: f64,
        clock_rate: f64,
        total_objects: usize,
    ) -> Self {
        let hit_window = 2.0 * great_hit_window;

        let overall_difficulty = (79.5 - hit_window / 2.0) / 6.0;
        let preempt = time_preempt / clock_rate;

        let aim = Aim::new(
            mods.clone(),
            true,
            overall_difficulty,
            scaling_factor.radius,
        );
        let aim_no_sliders = Aim::new(
            mods.clone(),
            false,
            overall_difficulty,
            scaling_factor.radius,
        );
        let speed = Speed::new(mods.clone(), hit_window);
        let flashlight = Flashlight::new(
            mods,
            total_objects as i32,
            overall_difficulty,
            scaling_factor.radius,
            time_preempt,
        );
        let reading = Reading::new(mods, preempt, time_preempt, overall_difficulty);

        Self {
            aim,
            aim_no_sliders,
            speed,
            flashlight,
            reading,
        }
    }

    pub fn process(&mut self, curr: &OsuDifficultyObject<'_>, objects: &[OsuDifficultyObject<'_>]) {
        self.aim.process(curr, objects);
        self.aim_no_sliders.process(curr, objects);
        self.speed.process(curr, objects);
        self.flashlight.process(curr, objects);
        self.reading.process(curr, objects);
    }
}

fn count_top_weighted_sliders(slider_strains: &[f64], consistent_top_strain: f64) -> f64 {
    if consistent_top_strain == 0.0 {
        return 0.0;
    }

    slider_strains
        .iter()
        .map(|s| logistic(*s / consistent_top_strain, 0.88, 10.0, Some(1.1)))
        .sum()
}
