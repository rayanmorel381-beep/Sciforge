use crate::components::powertrain::transmissions::assemblies::manuals::ManualGearbox;

pub fn t7_u90() -> ManualGearbox { ManualGearbox::seven_speed(vec![(8,52),(10,47),(13,43),(16,39),(20,35),(24,31),(28,26)], (9,56)) }
pub fn t7_u110() -> ManualGearbox { ManualGearbox::seven_speed(vec![(8,54),(10,49),(13,45),(16,41),(20,37),(24,33),(28,28)], (9,58)) }
pub fn t7_u130() -> ManualGearbox { ManualGearbox::seven_speed(vec![(8,56),(10,51),(13,47),(16,43),(20,39),(24,35),(28,30)], (9,60)) }
pub fn t7_r150() -> ManualGearbox { ManualGearbox::seven_speed(vec![(7,52),(9,47),(12,43),(15,39),(19,35),(23,31),(27,27)], (8,56)) }
pub fn t7_r175() -> ManualGearbox { ManualGearbox::seven_speed(vec![(7,54),(9,49),(12,45),(15,41),(19,37),(23,33),(27,29)], (8,58)) }
pub fn t7_r200() -> ManualGearbox { ManualGearbox::seven_speed(vec![(7,56),(9,51),(12,47),(15,43),(19,39),(23,35),(27,31)], (8,60)) }
pub fn t7_h230() -> ManualGearbox { ManualGearbox::seven_speed(vec![(6,52),(8,47),(11,43),(14,39),(18,35),(22,31),(26,28)], (7,56)) }
pub fn t7_h260() -> ManualGearbox { ManualGearbox::seven_speed(vec![(6,54),(8,49),(11,45),(14,41),(18,37),(22,33),(26,30)], (7,58)) }
pub fn t7_h300() -> ManualGearbox { ManualGearbox::seven_speed(vec![(6,56),(8,51),(11,47),(14,43),(18,39),(22,35),(26,32)], (7,60)) }
pub fn t7_xt350() -> ManualGearbox { ManualGearbox::seven_speed(vec![(5,52),(7,47),(10,43),(13,39),(17,35),(21,32),(25,29)], (6,56)) }
pub fn t7_xt400() -> ManualGearbox { ManualGearbox::seven_speed(vec![(5,54),(7,49),(10,45),(13,41),(17,37),(21,34),(25,31)], (6,58)) }
