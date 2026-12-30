/*
 * Port of OpenJDK 25 HotSpot FinalImageRecipes (Project Leyden / JEP 483)
 * (share/cds/finalImageRecipes.hpp / finalImageRecipes.cpp)
 */

/// Records AOT assembly recipes captured during training run (`FinalImageRecipes`).
#[derive(Clone, Debug, Default)]
pub struct FinalImageRecipes {
    pub classes_to_link: Vec<String>,
    pub dynamic_proxies: Vec<Vec<String>>,
    pub reflection_data_classes: Vec<String>,
}

impl FinalImageRecipes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_class_to_link(&mut self, class_name: impl Into<String>) {
        self.classes_to_link.push(class_name.into());
    }

    pub fn add_dynamic_proxy(&mut self, interfaces: Vec<String>) {
        self.dynamic_proxies.push(interfaces);
    }
}
