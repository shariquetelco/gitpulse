use crate::{
    animation::AnimationState,
    git_engine::{GitData, GitEngine},
};
use anyhow::Result;

pub struct App {
    pub git_data: GitData,
    pub animation: AnimationState,
    pub repo_path: String,
    pub tick_count: u64,
    pub speed_multiplier: f64,
}

impl App {
    pub fn new(repo_path: &str) -> Result<Self> {
        let engine = GitEngine::new(repo_path)?;
        let git_data = engine.collect()?;
        let animation = AnimationState::new(&git_data);

        Ok(Self {
            git_data,
            animation,
            repo_path: repo_path.to_string(),
            tick_count: 0,
            speed_multiplier: 1.0,
        })
    }

    pub fn tick(&mut self) {
        self.tick_count += 1;
        self.animation.update(&self.git_data, self.tick_count);

        // Refresh git data every 120 ticks (~6 seconds at 50ms)
        if self.tick_count % 120 == 0 {
            let _ = self.refresh_git_data();
        }
    }

    pub fn refresh_git_data(&mut self) -> Result<()> {
        let engine = GitEngine::new(&self.repo_path)?;
        self.git_data = engine.collect()?;
        self.animation.sync(&self.git_data);
        Ok(())
    }

    pub fn increase_speed(&mut self) {
        self.speed_multiplier = (self.speed_multiplier * 1.5).min(5.0);
    }

    pub fn decrease_speed(&mut self) {
        self.speed_multiplier = (self.speed_multiplier / 1.5).max(0.2);
    }
}
