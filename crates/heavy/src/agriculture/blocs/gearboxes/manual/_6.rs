use crate::components::powertrain::transmissions::assemblies::manuals::ManualGearbox;

pub fn t6_c40() -> ManualGearbox { ManualGearbox::six_speed(vec![(9,48),(12,41),(15,35),(19,31),(23,27),(27,22)], (10,51)) }
pub fn t6_c55() -> ManualGearbox { ManualGearbox::six_speed(vec![(9,50),(12,43),(15,37),(19,32),(24,28),(28,23)], (10,53)) }
pub fn t6_c70() -> ManualGearbox { ManualGearbox::six_speed(vec![(9,52),(12,45),(15,39),(19,34),(24,30),(28,25)], (10,55)) }
pub fn t6_u85() -> ManualGearbox { ManualGearbox::six_speed(vec![(8,48),(11,43),(14,38),(18,33),(22,29),(26,24)], (9,52)) }
pub fn t6_u100() -> ManualGearbox { ManualGearbox::six_speed(vec![(8,50),(11,45),(14,40),(18,35),(22,31),(26,26)], (9,54)) }
pub fn t6_u120() -> ManualGearbox { ManualGearbox::six_speed(vec![(8,52),(11,47),(14,42),(18,37),(22,33),(26,27)], (9,56)) }
pub fn t6_r140() -> ManualGearbox { ManualGearbox::six_speed(vec![(7,48),(10,44),(13,39),(17,35),(21,31),(25,26)], (8,52)) }
pub fn t6_r160() -> ManualGearbox { ManualGearbox::six_speed(vec![(7,50),(10,46),(13,41),(17,37),(21,33),(25,28)], (8,54)) }
pub fn t6_r180() -> ManualGearbox { ManualGearbox::six_speed(vec![(7,52),(10,48),(13,43),(17,39),(21,35),(25,30)], (8,56)) }
pub fn t6_h220() -> ManualGearbox { ManualGearbox::six_speed(vec![(6,48),(9,44),(12,40),(16,36),(20,32),(24,27)], (7,52)) }
pub fn t6_h260() -> ManualGearbox { ManualGearbox::six_speed(vec![(6,50),(9,46),(12,42),(16,38),(20,34),(24,29)], (7,54)) }
pub fn t6_h300() -> ManualGearbox { ManualGearbox::six_speed(vec![(6,52),(9,48),(12,44),(16,40),(20,36),(24,31)], (7,56)) }
