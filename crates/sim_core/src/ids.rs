//! Stable, typed identities. IDs are allocated by the simulation in a fixed
//! order and never derived from names, scene nodes or animation clips.

use crate::codec::{Dec, DecodeError, Enc, Persist};
use std::fmt;

macro_rules! id_type {
    ($name:ident, $prefix:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);
        impl $name {
            pub const PREFIX: &'static str = $prefix;
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}-{:04}", $prefix, self.0)
            }
        }
        impl Persist for $name {
            fn save(&self, e: &mut Enc) {
                e.u32(self.0)
            }
            fn load(d: &mut Dec) -> Result<Self, DecodeError> {
                Ok($name(d.u32()?))
            }
        }
    };
}

id_type!(ResidentId, "RES");
id_type!(HouseholdId, "HH");
id_type!(BuildingId, "BLD");
id_type!(UnitId, "UNIT");
id_type!(ShopId, "SHOP");
id_type!(JobId, "JOB");
id_type!(PlaceId, "PLACE");
id_type!(NodeId, "N");
id_type!(EdgeId, "E");
id_type!(AccessId, "ACC");
id_type!(ShipmentId, "SHP");
id_type!(PayloadId, "PAY");
id_type!(CartId, "CART");
id_type!(RepairId, "REP");
id_type!(CommandId, "CMD");
id_type!(RoadId, "ROAD");
id_type!(JunctionId, "JCT");
id_type!(ApproachId, "APR");
id_type!(MovementId, "MOV");
id_type!(CrossingId, "XNG");
id_type!(BusinessId, "BIZ");
id_type!(OrderId, "ORD");
id_type!(VehicleId, "VEH");
id_type!(BusId, "BUS");
id_type!(DogId, "DOG");
id_type!(IncidentId, "INC");
id_type!(CaseId, "CASE");
id_type!(ResponderId, "RSP");
id_type!(VillageId, "VIL");
id_type!(AnimalId, "ANI");
