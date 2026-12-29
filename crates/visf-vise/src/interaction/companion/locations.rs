//! Verified companion landmarks, safehouse zones and interior/spawn selection helpers.
//!
//! Coordinates come from `data.rpf/2e55b32423e42a7f.zmt` and live navmesh traversals.

use super::*;

/// Mandy's Key Lento house exterior pickup spot (clear of porch walls).
pub(crate) const MANDY_HOUSE_PICKUP_POS: Vec3 = Vec3::new(-2207.06, -5453.07, 3.82);

/// Jason's Key Lento Safehouse primary interior center, safehouse east wing, and verified ground-level
/// navmesh walk-up / exit coordinates measured from live `CPedGroup` navmesh traversal around the crib.
pub(crate) const JASON_CRIB_CENTER: Vec3 = Vec3::new(-2350.60, -5530.50, 7.90);
pub(crate) const JASON_CRIB_EAST_DRIVEWAY: Vec3 = Vec3::new(-2325.00, -5529.00, 6.00);
pub(crate) const JASON_CRIB_STAIRS_FOOT: Vec3 = Vec3::new(-2356.70, -5524.90, 3.00);
pub(crate) const JASON_CRIB_SOUTH_YARD: Vec3 = Vec3::new(-2343.50, -5542.80, 2.90);
pub(crate) const JASON_CRIB_DISMISS_STREET: Vec3 = Vec3::new(-2324.80, -5517.50, 3.00);

/// Mode B threshold: if Jason is already within 80 m of his Key Lento Safehouse when texting Mandy,
/// she walks right up outside his crib instead of making him drive across Key Lento to pick her up.
pub(crate) const MODE_B_HOME_RADIUS_M: f32 = 80.0;

/// Distance at which Mandy switches from waiting at her house (Mode A) to actively following Jason.
pub(crate) const PICKUP_ENGAGE_DIST_M: f32 = 28.0;

/// Distance from Mandy's Key Lento house within which Mode A streams and spawns `cs_mandy` so
/// collision/population streaming around her house is guaranteed loaded first.
pub(crate) const PICKUP_SPAWN_RADIUS_M: f32 = 120.0;

/// Maximum time Jason has to arrive for a Mode A pickup before it expires cleanly (ms).
pub(crate) const PICKUP_TIMEOUT_MS: u64 = 20 * 60 * 1000;

/// Distance within which native crib `CUiPrompt`s appear when both Jason & Mandy are on foot in a safehouse.
pub(crate) const CRIB_PROMPT_DIST_M: f32 = 4.2;

/// Separation range set on Jason's `PLAYER_GROUP` (`CPedGroup + 0x101C`) before adding Mandy,
/// since `SET_PED_AS_GROUP_MEMBER` (`0x144BE21E0`) checks `IsWithinSeparationRange` (`0x144151920`).
pub(crate) const PLAYER_GROUP_SEPARATION_M: f32 = 250.0;

/// Abandon distance once Mandy is actively following Jason (meters).
pub(crate) const ABANDON_FOLLOW_DIST_M: f32 = 450.0;

/// Maximum wait for 2-stage model streaming before aborting cleanly (ms).
pub(crate) const MODEL_STREAM_TIMEOUT_MS: u64 = 15_000;

/// Maximum time Mandy walks away during dismissal before clean `QueueDestroy` (ms).
pub(crate) const DISMISS_MAX_MS: u64 = 25_000;

/// Distance Mandy walks away during dismissal before clean `QueueDestroy` (meters).
pub(crate) const DISMISS_DESPAWN_DIST_M: f32 = 38.0;

/// Verified player safehouses from `the Xbox title\data.rpf/2e55b32423e42a7f.zmt` (`map_interiors_attr`)
/// plus all 5 verified story safehouses from `levels.rpf` / `common.rpf`.
pub(crate) const PLAYER_SAFEHOUSE_ZONES: &[(&str, [f32; 3], f32)] = &[
    (
        "Jason's Key Lento Safehouse (Main)",
        [-2350.60, -5530.50, 7.90],
        24.0,
    ),
    (
        "Jason's Key Lento Safehouse (East)",
        [-2325.00, -5529.00, 6.00],
        14.0,
    ),
    ("Keys / Vice Safehouse #1", [-371.54, -1855.43, 5.74], 36.0),
    ("Northern Safehouse #2", [1388.97, 7072.27, 16.90], 32.0),
    ("Bayside Safehouse #3", [503.48, 1290.02, 2.00], 38.0),
    ("Upscale Safehouse #4", [-2159.74, -166.06, 4.15], 42.0),
    ("Apartment Safehouse #5", [-163.35, 1523.78, 2.17], 32.0),
    ("Port Gellhorn Safehouse #6", [-2884.47, 639.32, 3.95], 38.0),
    ("Keys Trailer Safehouse #7", [1582.48, -7247.69, 8.98], 35.0),
    ("Motel Safehouse #8", [606.45, -1418.48, 3.48], 32.0),
    (
        "The Y Hotel Safehouse (Lobby)",
        [1968.26, 1580.61, 3.60],
        55.0,
    ),
    (
        "The Y Hotel Safehouse (2F Suite)",
        [1942.59, 1584.75, 72.03],
        35.0,
    ),
    ("Starlet Motel Safehouse", [-5345.00, 3454.00, 65.80], 45.0),
    (
        "Billionaire Penthouse Safehouse",
        [0.47, -943.63, 183.33],
        45.0,
    ),
    (
        "Crosstown Story Apartment (nm16)",
        [-475.00, 1232.06, 11.10],
        28.0,
    ),
    // Room floor seen in play (elevator foyer at (1994.3, 1583.8, 25.7)); the lobby zone stops at z 19.6.
    (
        "The Y Hotel Safehouse (Room Floor)",
        [2003.00, 1592.00, 25.80],
        30.0,
    ),
];

/// Exact 64-bit `CInteriorProxy[+0x00]` keys of player/story safehouses verified in `the Xbox title\levels.rpf`.
pub(crate) const KNOWN_SAFEHOUSE_ARCH_KEYS: &[u64] = &[
    0x4F1C_E0D3_E649_D2BA, // ky35_hse_1_gfa_bespoke (Jason's Key Lento Safehouse)
    0x1566_A508_06E7_DA39, // nb15b_hot_1_gfa_bespoke (The Y Hotel Safehouse Lobby)
    0xB47B_F322_4F31_31C0, // nb15b_hot_1_f2 (The Y Hotel Safehouse 2F Suite)
    0x2186_FA83_11CC_554B, // lo_int101_mot_1_gfa_bespoke (Starlet Motel Safehouse A)
    0x9696_5AA3_D1BF_2DA9, // lo_int101_mot_1_gfb_bespoke (Starlet Motel Safehouse B)
    0x11FF_7832_FCA6_0BC2, // bk04_apt_1_gfa_bespoke (Billionaire Penthouse Safehouse)
    0xAE53_9E55_AEBE_E456, // nm16_apt_1_gfa_bespoke (Crosstown Story Apartment)
];

/// Vertical half-range for Mode B safehouse matching so street level underneath a high-rise
/// penthouse (`Z = 183.33`) or 2F suite (`Z = 72.03`) never falsely matches the upper floor.
pub(crate) const MODE_B_VERTICAL_TOLERANCE_M: f32 = 24.0;

/// Duration (ms) a companion must remain stranded on a different floor/exterior while the player
/// is inside a multi-floor safehouse interior before Mode A elevator/stair catch-up brings them
/// to the floor's verified entrance doorway/foyer.
pub(crate) const ELEVATOR_CATCHUP_DELAY_MS: u64 = 4_000;

/// Maximum time (ms) a companion walks toward an apartment/hotel doorway during interior dismissal
/// before cleanly despawning out the door.
pub(crate) const INTERIOR_DISMISS_MAX_MS: u64 = 12_000;

#[inline]
pub(crate) fn is_known_safehouse_arch_key(arch_key: u64) -> bool {
    arch_key != 0 && KNOWN_SAFEHOUSE_ARCH_KEYS.contains(&arch_key)
}

/// Verified native in-game blip style, sprite & modifier hashes (`mod-burglary/src/burglary.rs` & `6d1cc0f2d54799bb.ztd`).
pub(crate) const BLIP_STYLE_OBJECTIVE: u32 = joaat_ci("BLIP_STYLE_OBJECTIVE");
pub(crate) const BLIP_SPRITE_PARTNER: u32 = joaat_ci("blip_ambient_partner");
pub(crate) const BLIP_MODIFIER_GPS_WAYPOINT: u32 = 0x17A6_64B2;

pub(crate) const fn joaat_ci(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let mut b = bytes[i];
        if b >= b'A' && b <= b'Z' {
            b += 32;
        }
        h = h.wrapping_add(b as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h = h.wrapping_add(h << 15);
    h
}

/// Returns true if `pos` is inside any verified Leonida player safehouse zone (including Jason's Key Lento Safehouse).
pub(crate) fn is_in_any_safehouse(pos: Vec3) -> bool {
    for &(_, c, rad) in PLAYER_SAFEHOUSE_ZONES {
        let dx = pos.x - c[0];
        let dy = pos.y - c[1];
        if dx * dx + dy * dy <= rad * rad && (pos.z - c[2]).abs() <= 16.0 {
            return true;
        }
    }
    false
}

/// Live-engine safehouse check combining the 16 static `PLAYER_SAFEHOUSE_ZONES` with live
/// `CInteriorProxy` archetype matching against all 7 `KNOWN_SAFEHOUSE_ARCH_KEYS`.
pub(crate) fn is_in_any_safehouse_live(pos: Vec3) -> bool {
    if is_in_any_safehouse(pos) {
        return true;
    }
    let h = get_interior_at_coords(pos);
    if h > 0 {
        if let Some((arch_key, _, _)) = interior_proxy_info(h) {
            if is_known_safehouse_arch_key(arch_key) {
                return true;
            }
            // Indoors on any floor of a home's building (hotel rooms, penthouse, apartments): the
            // zone heights only cover one floor, but outdoors never gets here, so the street under a
            // penthouse still isn't home.
            if inside_home_building_area(pos) {
                return true;
            }
            // Logged once per interior, so a home the list misses can be added from the log.
            if LAST_UNKNOWN_INTERIOR.swap(arch_key, Ordering::Relaxed) != arch_key {
                tracing::info!(
                    "intimacy/bootycall: interior {arch_key:#018x} at ({:.1},{:.1},{:.1}) is not a known safehouse",
                    pos.x,
                    pos.y,
                    pos.z
                );
            }
        }
    }
    false
}

/// `pos` is within a safehouse zone's radius, at any height.
pub(crate) fn inside_home_building_area(pos: Vec3) -> bool {
    PLAYER_SAFEHOUSE_ZONES.iter().any(|&(_, c, rad)| {
        let (dx, dy) = (pos.x - c[0], pos.y - c[1]);
        dx * dx + dy * dy <= rad * rad
    })
}

pub(crate) static LAST_UNKNOWN_INTERIOR: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
#[test]
pub(crate) fn y_hotel_room_floor_counts_as_home() {
    assert!(is_in_any_safehouse(Vec3::new(2001.7, 1598.4, 25.8)));
    assert!(is_in_any_safehouse(Vec3::new(1994.3, 1583.8, 25.7)));
    // Any floor of the penthouse tower counts once indoors; far away never does.
    assert!(inside_home_building_area(Vec3::new(0.47, -943.63, 120.0)));
    assert!(!inside_home_building_area(Vec3::new(300.0, -943.63, 120.0)));
}

#[inline]
pub(crate) fn is_near_key_lento_crib(pos: Vec3) -> bool {
    pos.dist_2d(JASON_CRIB_CENTER)
        .min(pos.dist_2d(JASON_CRIB_EAST_DRIVEWAY))
        <= MODE_B_HOME_RADIUS_M
}

/// Returns true if `pos` is specifically inside Jason's Key Lento Safehouse (main stilt house or east wing).
#[cfg(test)]
pub(crate) fn is_in_jasons_key_lento_safehouse(pos: Vec3) -> bool {
    for &(_, c, rad) in &PLAYER_SAFEHOUSE_ZONES[..2] {
        let dx = pos.x - c[0];
        let dy = pos.y - c[1];
        if dx * dx + dy * dy <= rad * rad && (pos.z - c[2]).abs() <= 16.0 {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpawnMode {
    /// Mode A: Player is away from home (> 80 m) -> companion waits at their pickup spot.
    PickupAtMandyHouse,
    /// Mode B: Player is already at/near a safehouse (<= 80 m) -> companion walks up to the crib/apartment.
    WalkUpAtJasonsCrib,
}

/// Pure helper selecting Mode A (pickup at companion's spot) vs Mode B (walk up at the player's
/// safehouse) across all 16 verified Leonida `PLAYER_SAFEHOUSE_ZONES` with vertical floor guard.
pub(crate) fn select_spawn_mode(player_pos: Vec3) -> SpawnMode {
    if is_near_key_lento_crib(player_pos) {
        return SpawnMode::WalkUpAtJasonsCrib;
    }
    for &(_, c, _) in &PLAYER_SAFEHOUSE_ZONES[2..] {
        let center = Vec3::new(c[0], c[1], c[2]);
        if player_pos.dist_2d(center) <= MODE_B_HOME_RADIUS_M
            && (player_pos.z - c[2]).abs() <= MODE_B_VERTICAL_TOLERANCE_M
        {
            return SpawnMode::WalkUpAtJasonsCrib;
        }
    }
    SpawnMode::PickupAtMandyHouse
}

/// Live-engine Mode A vs Mode B selector (covers all 16 `PLAYER_SAFEHOUSE_ZONES` plus any live
/// `CInteriorProxy` matching `KNOWN_SAFEHOUSE_ARCH_KEYS`).
pub(crate) fn select_spawn_mode_live(player_pos: Vec3) -> SpawnMode {
    if select_spawn_mode(player_pos) == SpawnMode::WalkUpAtJasonsCrib
        || is_in_any_safehouse_live(player_pos)
    {
        SpawnMode::WalkUpAtJasonsCrib
    } else {
        SpawnMode::PickupAtMandyHouse
    }
}

/// Returns `(blip_label, gps_coords)` for the nearest Leonida safehouse to `player_pos` for Mode A
/// post-pickup GPS routing. Uses `JASON_CRIB_DISMISS_STREET` for Jason's Key Lento Safehouse and
/// routes multi-floor hotel suites to their street-level lobby entrance.
pub(crate) fn nearest_safehouse_for_gps(
    player_pos: Vec3,
    owner: ActiveProtagonist,
) -> (&'static str, Vec3) {
    let mut best_dist = player_pos
        .dist_2d(JASON_CRIB_CENTER)
        .min(player_pos.dist_2d(JASON_CRIB_EAST_DRIVEWAY));
    let mut best_label = match owner {
        ActiveProtagonist::Jason => "Jason's Place",
        ActiveProtagonist::Lucia => "Your Place",
    };
    let mut best_pos = JASON_CRIB_DISMISS_STREET;

    for &(name, c, _) in &PLAYER_SAFEHOUSE_ZONES[2..] {
        // Route arrivals at either upper floor to the same street-level lobby.
        if name.contains("2F Suite") || name.contains("Room Floor") {
            continue;
        }
        let target = Vec3::new(c[0], c[1], c[2]);
        let d = player_pos.dist_2d(target);
        if d < best_dist {
            best_dist = d;
            best_label = "Your Place";
            best_pos = target;
        }
    }
    (best_label, best_pos)
}

/// Pure helper picking a clean ground-level Mode B spawn point outside whichever Leonida safehouse
/// the player is currently at or near.
///
/// For Jason's Key Lento Safehouse (`zones[0..2]`): preserves the exact proven `JASON_CRIB_STAIRS_FOOT` /
/// `JASON_CRIB_SOUTH_YARD` logic. For any other verified Leonida safehouse (`zones[2..]`), prefers
/// zones on the player's vertical band (`|dz| <= 24 m`) and spawns ~15 m outside the safehouse center
/// opposite the player so the companion walks up cleanly out of view.
pub(crate) fn choose_mode_b_spawn(player_pos: Vec3) -> Vec3 {
    if is_near_key_lento_crib(player_pos) {
        let at_ground_level = (player_pos.z - JASON_CRIB_STAIRS_FOOT.z).abs() < 2.2;
        return if at_ground_level && player_pos.dist_2d(JASON_CRIB_STAIRS_FOOT) < 10.0 {
            JASON_CRIB_SOUTH_YARD
        } else {
            JASON_CRIB_STAIRS_FOOT
        };
    }
    let nearest = PLAYER_SAFEHOUSE_ZONES[2..]
        .iter()
        .filter(|&&(_, c, _)| (player_pos.z - c[2]).abs() <= MODE_B_VERTICAL_TOLERANCE_M)
        .min_by(|a, b| {
            let da = player_pos.dist_2d(Vec3::new(a.1[0], a.1[1], a.1[2]));
            let db = player_pos.dist_2d(Vec3::new(b.1[0], b.1[1], b.1[2]));
            da.total_cmp(&db)
        })
        .or_else(|| {
            PLAYER_SAFEHOUSE_ZONES[2..].iter().min_by(|a, b| {
                let da = player_pos.dist(Vec3::new(a.1[0], a.1[1], a.1[2]));
                let db = player_pos.dist(Vec3::new(b.1[0], b.1[1], b.1[2]));
                da.total_cmp(&db)
            })
        });
    if let Some((_, c, _)) = nearest {
        let center = Vec3::new(c[0], c[1], c[2]);
        let dx = center.x - player_pos.x;
        let dy = center.y - player_pos.y;
        let len = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = if len > 1.0 {
            (dx / len, dy / len)
        } else {
            (1.0, 0.0)
        };
        let candidate = Vec3::new(center.x + ux * 15.0, center.y + uy * 15.0, c[2]);
        if candidate.dist_2d(player_pos) >= 12.0 {
            return candidate;
        }
        return Vec3::new(player_pos.x - ux * 15.0, player_pos.y - uy * 15.0, c[2]);
    }
    JASON_CRIB_STAIRS_FOOT
}

/// Crosstown Story Apartment (`nm16_apt_1_gfa_bespoke`, `arch_key = 0xAE53_9E55_AEBE_E456`)
/// verified inside open foyer/hallway spots (strictly on the INSIDE apartment side of the locked
/// front entrance door at `(-481.75, 1223.92, 7.09)`, proven by live companion walk paths).
pub(crate) const CROSSTOWN_APT_ARCH_KEY: u64 = 0xAE53_9E55_AEBE_E456;
pub(crate) const CROSSTOWN_APT_FOYER_INSIDE: Vec3 = Vec3::new(-479.40, 1227.70, 8.05);
pub(crate) const CROSSTOWN_APT_HALL_FALLBACK: Vec3 = Vec3::new(-475.00, 1232.00, 8.05);
pub(crate) const CROSSTOWN_APT_FRONT_DOOR: Vec3 = Vec3::new(-481.75, 1223.92, 7.09);

/// Pure geometric helper: returns `true` when candidate spawn `stand` is on the player-facing side
/// of `door_pos` (positive dot product along XY), preventing spawns on the locked/exterior/alcove
/// side behind a front door.
#[inline]
pub(crate) fn is_on_player_side_of_door(door_pos: Vec3, stand: Vec3, player_pos: Vec3) -> bool {
    let sx = stand.x - door_pos.x;
    let sy = stand.y - door_pos.y;
    let px = player_pos.x - door_pos.x;
    let py = player_pos.y - door_pos.y;
    sx * px + sy * py > 0.0
}

/// Finds a guaranteed open same-interior floor spot `2.5..5.5m` from `ppos` with unobstructed
/// chest-height line-of-sight (`probe_world_ray`), used for interior stuck-spawn auto-rescue.
pub(crate) fn resolve_open_same_room_spot(
    ppos: Vec3,
    player_int: i32,
    occupied: &[Vec3],
) -> Option<Vec3> {
    if player_int <= 0 {
        return None;
    }
    let p_chest = Vec3::new(ppos.x, ppos.y, ppos.z + 0.35);
    let mut best: Option<(f32, Vec3)> = None;
    for &radius in &[5.5f32, 4.5, 3.5, 2.6] {
        for k in 0..16 {
            let ang = (k as f32) * (std::f32::consts::TAU / 16.0);
            let cx = ppos.x + ang.cos() * radius;
            let cy = ppos.y + ang.sin() * radius;
            if get_interior_at_coords(Vec3::new(cx, cy, ppos.z)) != player_int {
                continue;
            }
            let Some(stand) = probe_floor_stand_pos(cx, cy, ppos.z) else {
                continue;
            };
            if get_interior_at_coords(stand) != player_int || (stand.z - ppos.z).abs() > 1.2 {
                continue;
            }
            let s_chest = Vec3::new(stand.x, stand.y, stand.z + 0.35);
            if crate::runtime::rva::probe_world_ray(
                p_chest,
                s_chest,
                crate::runtime::rva::WORLD_PROBE_FLAGS_MAP,
            )
            .is_some()
            {
                continue;
            }
            if occupied.iter().any(|p| p.dist(stand) < 0.85) {
                continue;
            }
            let dist = stand.dist_2d(ppos);
            if dist >= 2.2 && best.map_or(true, |(bd, _)| dist > bd) {
                best = Some((dist, stand));
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|(_, pos)| pos)
}

/// Resolves a verified same-floor doorway/foyer spawn position inside `player_int` using live
/// `CDoorSystemData::sm_Pool` + `GetInteriorAtCoords` + `WorldProbe` floor/headroom validation:
/// 0. Verified Crosstown Story Apartment inside foyer (`(-479.40, 1227.70)` — strictly inside the
///    locked front entrance door so companions NEVER trap behind `(-480.80, 1222.97)`).
/// 1. Unlocked entrance door on the player's floor (one side inside `player_int`, opposite outside) ->
///    spawns on the verified player-facing inside foyer side (`1.25 m` in) so the companion walks straight in.
/// 2. Locked entrance/elevator door on the player's floor (e.g., high-rise penthouse elevator door) ->
///    spawns on the verified player-facing inside foyer side (`1.35 m` in) with unobstructed clearance.
/// 3. Any unlocked interior door on the player's floor (`>= 2.8 m` from player, preferring farther).
/// 4. Same-`CInteriorProxy` radial foyer scan (`10..2.4 m`, 16 directions, solid floor + clear headroom).
///
/// Returns `(spawn_pos, optional_exit_door_pos)` or `None` if no valid solid same-interior floor exists.
pub(crate) fn resolve_interior_entry_point(
    ppos: Vec3,
    player_int: i32,
) -> Option<(Vec3, Option<Vec3>)> {
    if player_int <= 0 {
        return None;
    }

    // Tier 0: Verified Crosstown Story Apartment inside foyer (strictly inside the locked front door).
    if let Some((arch_key, _, _)) = interior_proxy_info(player_int) {
        if arch_key == CROSSTOWN_APT_ARCH_KEY {
            let candidates = if ppos.dist_2d(CROSSTOWN_APT_FOYER_INSIDE) >= 3.0 {
                [CROSSTOWN_APT_FOYER_INSIDE, CROSSTOWN_APT_HALL_FALLBACK]
            } else {
                [CROSSTOWN_APT_HALL_FALLBACK, CROSSTOWN_APT_FOYER_INSIDE]
            };
            for cand in candidates {
                if let Some(stand) = probe_floor_stand_pos(cand.x, cand.y, ppos.z) {
                    if get_interior_at_coords(stand) == player_int
                        && (stand.z - ppos.z).abs() <= 1.5
                    {
                        tracing::info!(
                            "intimacy/bootycall: interior entry resolved via verified Crosstown apartment foyer (int={player_int}, dist={:.1}m, pos=({:.2},{:.2},{:.2}))",
                            stand.dist_2d(ppos),
                            stand.x,
                            stand.y,
                            stand.z
                        );
                        return Some((stand, Some(CROSSTOWN_APT_FRONT_DOOR)));
                    }
                }
            }
        }
    }

    let doors = scan_same_floor_doors(ppos, 28.0, 2.4);
    let mut tier1_unlocked_entrance: Option<(f32, Vec3, Vec3)> = None;
    let mut tier2_locked_entrance: Option<(f32, Vec3, Vec3)> = None;
    let mut tier3_unlocked_interior: Option<(f32, Vec3, Vec3)> = None;

    for (dpos, fwd, locked) in doors {
        let right = Vec3::new(fwd.y, -fwd.x, 0.0);
        for axis in [fwd, right] {
            if axis.len_sq() < 0.25 {
                continue;
            }
            for sign in [1.0f32, -1.0f32] {
                let offset = if locked { 1.35 } else { 1.25 };
                let inside_xy = Vec3::new(
                    dpos.x + axis.x * sign * offset,
                    dpos.y + axis.y * sign * offset,
                    ppos.z,
                );
                let outside_probe = Vec3::new(
                    dpos.x - axis.x * sign * 2.1,
                    dpos.y - axis.y * sign * 2.1,
                    ppos.z,
                );
                if get_interior_at_coords(inside_xy) != player_int {
                    continue;
                }
                let Some(stand) = probe_floor_stand_pos(inside_xy.x, inside_xy.y, ppos.z) else {
                    continue;
                };
                if get_interior_at_coords(stand) != player_int {
                    continue;
                }
                // Never spawn on the closed/exterior/alcove side behind a locked entrance door!
                if locked && !is_on_player_side_of_door(dpos, stand, ppos) {
                    continue;
                }
                // Require at least 0.85m of unobstructed chest-height clearance toward the player
                // so the companion doesn't spawn pinned inside a doorframe or closet wall.
                let to_p = Vec3::new(ppos.x - stand.x, ppos.y - stand.y, 0.0);
                let to_p_len = to_p.len_sq().sqrt();
                if to_p_len > 1.0 {
                    let step = Vec3::new(
                        stand.x + (to_p.x / to_p_len) * 0.85,
                        stand.y + (to_p.y / to_p_len) * 0.85,
                        stand.z + 0.35,
                    );
                    let start = Vec3::new(stand.x, stand.y, stand.z + 0.35);
                    if crate::runtime::rva::probe_world_ray(
                        start,
                        step,
                        crate::runtime::rva::WORLD_PROBE_FLAGS_MAP,
                    )
                    .is_some()
                    {
                        continue;
                    }
                }
                let dist = stand.dist_2d(ppos);
                let is_entrance = get_interior_at_coords(outside_probe) != player_int;
                if is_entrance && dist >= 2.2 && dist <= 22.0 {
                    if !locked {
                        if tier1_unlocked_entrance.map_or(true, |(best_d, _, _)| dist > best_d) {
                            tier1_unlocked_entrance = Some((dist, stand, dpos));
                        }
                    } else if tier2_locked_entrance.map_or(true, |(best_d, _, _)| dist > best_d) {
                        tier2_locked_entrance = Some((dist, stand, dpos));
                    }
                } else if !locked && dist >= 2.8 && dist <= 18.0 {
                    if tier3_unlocked_interior.map_or(true, |(best_d, _, _)| dist > best_d) {
                        tier3_unlocked_interior = Some((dist, stand, dpos));
                    }
                }
            }
        }
    }

    if let Some((dist, stand, door)) = tier1_unlocked_entrance {
        tracing::info!(
            "intimacy/bootycall: interior entry resolved via unlocked entrance door (int={player_int}, dist={dist:.1}m, pos=({:.2},{:.2},{:.2}))",
            stand.x,
            stand.y,
            stand.z
        );
        return Some((stand, Some(door)));
    }
    if let Some((dist, stand, door)) = tier2_locked_entrance {
        tracing::info!(
            "intimacy/bootycall: interior entry resolved via elevator/front foyer door (int={player_int}, dist={dist:.1}m, pos=({:.2},{:.2},{:.2}))",
            stand.x,
            stand.y,
            stand.z
        );
        return Some((stand, Some(door)));
    }
    if let Some((dist, stand, door)) = tier3_unlocked_interior {
        tracing::info!(
            "intimacy/bootycall: interior entry resolved via same-floor interior door (int={player_int}, dist={dist:.1}m, pos=({:.2},{:.2},{:.2}))",
            stand.x,
            stand.y,
            stand.z
        );
        return Some((stand, Some(door)));
    }

    // Tier 4: No pooled doors matched — scan 16 radial directions inside the same CInteriorProxy
    // and pick the farthest verified solid floor with clear headroom.
    let mut best_ring: Option<(f32, Vec3)> = None;
    for &radius in &[10.0f32, 8.0, 6.0, 4.5, 3.2, 2.4] {
        for k in 0..16 {
            let ang = (k as f32) * (std::f32::consts::TAU / 16.0);
            let cx = ppos.x + ang.cos() * radius;
            let cy = ppos.y + ang.sin() * radius;
            if get_interior_at_coords(Vec3::new(cx, cy, ppos.z)) != player_int {
                continue;
            }
            let Some(stand) = probe_floor_stand_pos(cx, cy, ppos.z) else {
                continue;
            };
            if get_interior_at_coords(stand) != player_int {
                continue;
            }
            let dist = stand.dist_2d(ppos);
            if dist >= 2.2 && best_ring.map_or(true, |(best_d, _)| dist > best_d) {
                best_ring = Some((dist, stand));
            }
        }
        if best_ring.is_some() {
            break;
        }
    }
    if let Some((dist, stand)) = best_ring {
        tracing::info!(
            "intimacy/bootycall: interior entry resolved via same-CInteriorProxy foyer ring (int={player_int}, dist={dist:.1}m, pos=({:.2},{:.2},{:.2}))",
            stand.x,
            stand.y,
            stand.z
        );
        return Some((stand, Some(stand)));
    }
    None
}

/// Live-engine Mode B spawn resolver:
/// - Preserves Jason's Key Lento Safehouse outdoor stairs walk-up unchanged.
/// - Inside any other safehouse interior (`player_int > 0`, including multi-floor apartments, Y Hotel
///   2F Suite, and Billionaire Penthouse), resolves a verified same-floor doorway/foyer spawn point.
/// - Outdoors near any other safehouse, picks the ground-level walk-up point and snaps Z to ground.
pub(crate) fn resolve_mode_b_spawn_live(ppos: Vec3) -> (Vec3, Option<Vec3>) {
    if is_near_key_lento_crib(ppos) {
        return (choose_mode_b_spawn(ppos), None);
    }
    let player_int = get_interior_at_coords(ppos);
    if player_int > 0 {
        if let Some(res) = resolve_interior_entry_point(ppos, player_int) {
            return res;
        }
        tracing::warn!(
            "intimacy/bootycall: inside safehouse interior {player_int} at ({:.2},{:.2},{:.2}) but no same-floor doorway/foyer resolved — falling back to zone spawn",
            ppos.x,
            ppos.y,
            ppos.z
        );
    }
    let fallback = choose_mode_b_spawn(ppos);
    let snapped = probe_floor_stand_pos(fallback.x, fallback.y, fallback.z).unwrap_or(fallback);
    (snapped, None)
}

/// Pure helper deciding whether Mode A (`PickupAtMandyHouse`) should defer streaming/spawning
/// until Jason approaches within `PICKUP_SPAWN_RADIUS_M` (120 m) of `pickup_pos` so world
/// collision and streaming are loaded around the pickup spot.
pub(crate) fn should_defer_pickup_spawn_for(
    mode: SpawnMode,
    player_pos: Vec3,
    pickup_pos: Vec3,
) -> bool {
    mode == SpawnMode::PickupAtMandyHouse && player_pos.dist_2d(pickup_pos) > PICKUP_SPAWN_RADIUS_M
}

/// Pure helper deciding whether Mode A (`PickupAtMandyHouse`) should defer streaming/spawning
/// `cs_mandy` until Jason approaches within `PICKUP_SPAWN_RADIUS_M` (120 m) of her house.
#[cfg(test)]
pub(crate) fn should_defer_pickup_spawn(mode: SpawnMode, player_pos: Vec3) -> bool {
    should_defer_pickup_spawn_for(mode, player_pos, MANDY_HOUSE_PICKUP_POS)
}

/// Pure helper deciding whether native bottom-right crib interaction prompts should be visible
/// when `at_safehouse` has already been evaluated (e.g. via `is_in_any_safehouse_live`).
pub(crate) fn should_show_crib_prompts_at(
    at_safehouse: bool,
    player_pos: Vec3,
    mandy_pos: Vec3,
    player_in_veh: bool,
    mandy_in_veh: bool,
    phone_open: bool,
    modal_open: bool,
    scene_active: bool,
) -> bool {
    !player_in_veh
        && !mandy_in_veh
        && !phone_open
        && !modal_open
        && !scene_active
        && at_safehouse
        && player_pos.dist(mandy_pos) <= CRIB_PROMPT_DIST_M
}

/// Pure helper deciding whether native bottom-right crib interaction prompts should be visible.
#[cfg(test)]
pub(crate) fn should_show_crib_prompts(
    player_pos: Vec3,
    mandy_pos: Vec3,
    player_in_veh: bool,
    mandy_in_veh: bool,
    phone_open: bool,
    modal_open: bool,
    scene_active: bool,
) -> bool {
    should_show_crib_prompts_at(
        is_in_any_safehouse(player_pos),
        player_pos,
        mandy_pos,
        player_in_veh,
        mandy_in_veh,
        phone_open,
        modal_open,
        scene_active,
    )
}
