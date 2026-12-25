use crate::logic::scan::Signature;

pub const APP_POINTER: Signature = Signature {
    name: "app pointer",
    pattern: "A1 ?? ?? ?? ?? 8B 88 68 08 00 00 88 99 09 56 00 00",
    offset: 1,
};

pub const COOLDOWN: Signature = Signature {
    name: "cooldown",
    pattern: "FF 47 24 8B 47 24 3B 47 28 ?? ?? C7 47 24 00 00 00 00",
    offset: 9,
};

pub const ZOMBIE_DAMAGE: Signature = Signature {
    name: "damage zombie",
    pattern: "?? ?? ?? ?? 89 44 24 10 8B C7 89 AF C8 00 00 00",
    offset: 0,
};

pub const ZOMBIE_SHIELD_DAMAGE: Signature = Signature {
    name: "damage perisai",
    pattern: "8B 54 24 18 ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? 29 86 DC 00 00 00",
    offset: 4,
};

pub const ZOMBIE_HELM_DAMAGE: Signature = Signature {
    name: "damage helm",
    pattern: "?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? 89 74 24 0C 89 8D D0 00 00 00",
    offset: 0,
};

pub const POTATO_MINE_TIMER: Signature = Signature {
    name: "timer potato mine",
    pattern: "8B 45 08 C7 40 54 ?? ?? 00 00 8B D8 E9",
    offset: 3,
};

pub const CHOMPER_TIMER: Signature = Signature {
    name: "timer chomper",
    pattern: "C7 47 3C 0D 00 00 00 C7 47 54 ?? ?? 00 00",
    offset: 7,
};

pub const ZOMBIE_MOVE: Signature = Signature {
    name: "gerak zombie",
    pattern: "83 7E 24 07 ?? ?? ?? 0F 85 A0 00 00 00",
    offset: 4,
};

pub const PLANT_BITE: Signature = Signature {
    name: "gigitan tanaman",
    pattern: "?? ?? ?? ?? 8B 4E 40 C7 86 B4 00 00 00 32 00 00 00",
    offset: 0,
};

pub const PLANT_BITE_EXTRA: Signature = Signature {
    name: "gigitan tambahan",
    pattern: "83 F8 1E 75 06 ?? ?? ?? 89 4E 40",
    offset: 5,
};