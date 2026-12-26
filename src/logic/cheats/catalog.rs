use super::freeze::Freeze;
use super::patch::Patch;
use crate::logic::game::{offsets, signatures};

pub enum Action {
    Freeze(Freeze),
    Patch(&'static [Patch]),
}

pub struct Cheat {
    pub name: [&'static str; 2],
    pub action: Action,
}

pub const CATALOG: [Cheat; 6] = [
    Cheat {
        name: ["Sun tak terbatas", "Infinite sun"],
        action: Action::Freeze(Freeze {
            owner: offsets::APP_BOARD,
            field: offsets::BOARD_SUN,
            value: 9999,
        }),
    },
    Cheat {
        name: ["Coin tak terbatas", "Infinite coins"],
        action: Action::Freeze(Freeze {
            owner: offsets::APP_PROFILE,
            field: offsets::PROFILE_COINS,
            value: 999999,
        }),
    },
    Cheat {
        name: ["Tanpa cooldown", "No cooldown"],
        action: Action::Patch(&[
            Patch {
                signature: signatures::COOLDOWN,
                original: &[0x7E, 0x14],
                patched: &[0x90, 0x90],
            },
            Patch {
                signature: signatures::POTATO_MINE_TIMER,
                original: &[0xC7, 0x40, 0x54, 0xDC, 0x05, 0x00, 0x00],
                patched: &[0xC7, 0x40, 0x54, 0x01, 0x00, 0x00, 0x00],
            },
            Patch {
                signature: signatures::CHOMPER_TIMER,
                original: &[0xC7, 0x47, 0x54, 0xA0, 0x0F, 0x00, 0x00],
                patched: &[0xC7, 0x47, 0x54, 0x01, 0x00, 0x00, 0x00],
            },
        ]),
    },
    Cheat {
        name: ["Instant kill", "Instant kill"],
        action: Action::Patch(&[
            Patch {
                signature: signatures::ZOMBIE_DAMAGE,
                original: &[0x2B, 0x6C, 0x24, 0x20],
                patched: &[0x31, 0xED, 0x90, 0x90],
            },
            Patch {
                signature: signatures::ZOMBIE_HELM_DAMAGE,
                original: &[
                    0x3B, 0xCE, 0x8B, 0xC1, 0x7C, 0x02, 0x8B, 0xC6, 0x2B, 0xF0, 0x2B, 0xC8,
                ],
                patched: &[
                    0x33, 0xC9, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
                ],
            },
            Patch {
                signature: signatures::ZOMBIE_SHIELD_DAMAGE,
                original: &[0x3B, 0xFA, 0x8B, 0xC7, 0x7C, 0x02, 0x8B, 0xC2, 0x2B, 0xD0],
                patched: &[0x8B, 0xC7, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90],
            },
        ]),
    },
    Cheat {
        name: ["Freeze zombie", "Freeze zombies"],
        action: Action::Patch(&[Patch {
            signature: signatures::ZOMBIE_MOVE,
            original: &[0xD9, 0x5E, 0x2C],
            patched: &[0xDD, 0xD8, 0x90],
        }]),
    },
    Cheat {
        name: ["Tanaman kebal", "Invincible plants"],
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