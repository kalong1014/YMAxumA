pub mod education;
pub mod finance;
pub mod game;
pub mod manufacturing;
pub mod mall;
pub mod medical;
pub mod newbie;
pub mod saas;
pub mod social;

pub trait SceneAdapter {
    fn name(&self) -> &'static str;
    fn init(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn start(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>>;
}

pub struct SceneManager {
    pub adapters: Vec<Box<dyn SceneAdapter>>,
}

// 导出所有场景类型
pub use education::adapter::EducationSceneAdapter;
pub use finance::adapter::FinanceSceneAdapter;
pub use game::adapter::GameScene;
pub use mall::adapter::MallSceneAdapter;
pub use medical::adapter::MedicalSceneAdapter;
pub use newbie::NewbieScene;
pub use saas::adapter::SaasScene;
pub use social::adapter::SocialScene;

impl Default for SceneManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneManager {
    pub fn new() -> Self {
        Self {
            adapters: Vec::new(),
        }
    }

    pub fn register(&mut self, adapter: Box<dyn SceneAdapter>) {
        self.adapters.push(adapter);
    }

    pub fn init_all(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        for adapter in &mut self.adapters {
            adapter.init()?;
        }
        Ok(())
    }

    pub fn start_all(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        for adapter in &mut self.adapters {
            adapter.start()?;
        }
        Ok(())
    }

    pub fn stop_all(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        for adapter in &mut self.adapters {
            adapter.stop()?;
        }
        Ok(())
    }

    pub fn get_adapter(&self, name: &str) -> Option<&dyn SceneAdapter> {
        self.adapters
            .iter()
            .find(|a| a.name() == name)
            .map(|a| a.as_ref())
    }
}
