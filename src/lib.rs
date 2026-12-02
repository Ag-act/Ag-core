uniffi::setup_scaffolding!();
pub mod v1;
pub mod universal;
pub mod errors;
pub mod ffi;

use std::fs;
use v1::{HomeDataV1};
use std::path::PathBuf;
use universal::{DailyUniversal,TasksUniversal,TimeSinceUniversal};
use confy::ConfyError;
use serde::{Deserialize, Serialize};
use crate::errors::AgError;
use crate::v1::{gen_id_v1, TasksV1, DailyV1, TimeSinceV1};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    version: AgactVersions,
    home: String,
    projects: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version : AgactVersions::V1,
            home : String::new(),
            projects : Vec::new()
        }
    }
}

impl Config {
    pub fn write(&self) -> Result<(), AgError> {
        confy::store("Ag-act", None, self).map_err(|e| AgError::ConfigWriteError(e.to_string()));
        Ok(())
    }

    pub fn load() -> Result<Self, AgError> {
        confy::load("Ag-act", None).map_err(|e| AgError::ConfigReadError(e.to_string()))
    }

    pub fn set_version(&mut self, versions: AgactVersions) {
        self.version = versions;
    }

    pub fn set_home(&mut self, home: String) {
        self.home = home;
    }

    pub fn set_projects(&mut self, projects: Vec<String>) {
        self.projects = projects;
    }

    pub fn get_projects(&self) -> Vec<String> {
        self.projects.clone()
    }

    pub fn get_version(&self) -> &AgactVersions {
        &self.version
    }

    pub fn get_homes(&self) -> String {
        self.home.clone()
    }
}

#[derive(PartialEq, Debug, Serialize, Deserialize, Default,uniffi::Enum, Clone)]
pub enum AgactVersions {
    #[default]
    V1
}

// Universal
#[derive(Serialize ,Deserialize, Debug)]
#[serde(tag = "version", rename_all = "kebab-case")]
pub(crate) enum HomeData {
    #[serde(rename = "1")]
    V1(HomeDataV1),
}

pub struct DataHandler {
    tasks: Vec<TasksUniversal>,
    timed : Vec<TimeSinceUniversal>,
    daily : Vec<DailyUniversal>,
    version: AgactVersions
}

impl DataHandler {
    pub fn new(data : &String) -> Result<DataHandler, AgError> {
        let app_data =
            toml::from_str(&data).map_err(|e| AgError::HomeWriteError(e.to_string()))?;
        let mut tasks = Vec::<TasksUniversal>::new();
        let mut timed  = Vec::<TimeSinceUniversal>::new();
        let mut daily = Vec::<DailyUniversal>::new();
        let mut version = AgactVersions::V1;
        match app_data {
            HomeData::V1(data) => {
                tasks = data.tasks.iter().map(TasksUniversal::from).collect();
                timed = data.to_not.iter().map(TimeSinceUniversal::from).collect();
                daily = data.daily_tasks.iter().map(DailyUniversal::from).collect();
                version = AgactVersions::V1;
            }
        }
        let data = DataHandler { tasks,timed,daily,version };
        Ok(data)
    }
    pub fn default(config: &Config) -> DataHandler {
        Self {
            tasks: Vec::new(),
            timed: Vec::new(),
            daily: Vec::new(),
            version: config.version.clone()
        }
    }

    pub fn get_daily_tasks(&self) -> &Vec<DailyUniversal> {
        &self.daily
    }
    pub fn get_timed_tasks(&self) -> &Vec<TimeSinceUniversal> {
        &self.timed
    }
    pub fn get_tasks(&self) -> &Vec<TasksUniversal> {
        &self.tasks
    }
    pub fn get_daily_tasks_mut(&mut self) -> &mut Vec<DailyUniversal> {
        &mut self.daily
    }
    pub fn get_timed_tasks_mut(&mut self) -> &mut Vec<TimeSinceUniversal> {
        &mut self.timed
    }
    pub fn get_tasks_mut(&mut self) -> &mut Vec<TasksUniversal> {
        &mut self.tasks
    }

    pub fn write(&self, string: String) -> Result<(), toml::ser::Error>{
        let app_data = match self.version {
            AgactVersions::V1 => {
                HomeData::V1(HomeDataV1 {
                    daily_tasks : self.daily.iter().map(DailyV1::from).collect(),
                    tasks : self.tasks.iter().map(TasksV1::from).collect(),
                    to_not: self.timed.iter().map(TimeSinceV1::from).collect(),
                })
            }
        };

        fs::write(string, toml::to_string(&app_data)?).expect("ERROR: Write Failed");
        Ok(())
    }
}