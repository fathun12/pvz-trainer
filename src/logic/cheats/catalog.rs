use super::freeze::Freeze;
use super::patch::Patch;
use crate::logic::game::{offsets, signatures};

pub enum Action {
    Freeze(Freeze),
    Patch(&'static [Patch]),
}

pub struct Cheat {
    pub name: &'static str,
    pub action: Action,
}

pub const CATALOG: [Cheat; 6] = [
    Cheat {
        name: "Sun tak terbatas",
        action: Action::Freeze(Freeze {
            owner: offsets::APP_BOARD,
            field: offsets::BOARD_SUN,
            value: 9999,
        }),
    },
    Cheat {
        name: "Coin tak terbatas",
        action: Action::Freeze(Freeze {
            owner: offsets::APP_PROFILE,
            field: offsets::PROFILE_COINS,
            value: 99999,
        }),
    },
    Cheat {
        name: "Tanpa cooldown",
        action: Action::Patch(&[Patch {
            signature: signatures::COOLDOWN,
            original: &[0x7E, 0x14],
            patched: &[0x90, 0x90],
        }]),
    },
    Cheat {
        name: "Instant kill",
        action: Action::Patch(&[Patch {
            signature: signatures::ZOMBIE_DAMAGE,
            original: &[0x2B, 0x6C, 0x24, 0x20],
            patched: &[0x31, 0xED, 0x90, 0x90],
        }]),
    },
    Cheat {
        name: "Freeze zombie",
        action: Action::Patch(&[Patch {
            signature: signatures::ZOMBIE_MOVE,
            original: &[0xD9, 0x5E, 0x2C],
            patched: &[0xDD, 0xD8, 0x90],
        }]),
    },
    Cheat {
        name: "Tanaman kebal",
        action: Action::Patch(&[
            Patch {
                signature: signatures::PLANT_BITE,
                original: &[0x83, 0x46, 0x40, 0xFC],
                patched: &[0x83, 0x46, 0x40, 0x00],
            },
            Patch {
                signature: signatures::PLANT_BITE_EXTRA,
                original: &[0x83, 0xC1, 0xFC],
                patched: &[0x83, 0xC1, 0x00],
            },
        ]),
    },
];