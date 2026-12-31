//! Drop-in `.panim` binary animation pack loader, zero-dependency `pack.json` parser,
//! and frame sampler (with cross-fade blending).

use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

use crate::util::math::{Quat, Vec3};

const PANIM_MAGIC: &[u8; 4] = b"PANM";
const PANIM_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripLevel {
    None,
    StageLingerie,
    BottomsOnly,
    Bikini,
    Top,
    Full,
}

/// Direction of oral contact for a stage (`pack.json` optional `"oral_role"` field).
/// Defaults cleanly to `FemaleToMale` when `oral_mouth_open > 0.005` on existing packs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OralRole {
    None = 0,
    FemaleToMale = 1,
    MaleToFemale = 2,
    Mutual69 = 3,
}

impl OralRole {
    #[inline]
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::FemaleToMale,
            2 => Self::MaleToFemale,
            3 => Self::Mutual69,
            _ => Self::None,
        }
    }

    #[inline]
    pub fn female_gives_oral(self) -> bool {
        matches!(self, Self::FemaleToMale | Self::Mutual69)
    }

    #[inline]
    pub fn male_gives_oral(self) -> bool {
        matches!(self, Self::MaleToFemale | Self::Mutual69)
    }
}

/// Anatomical contact mode for a stage (`pack.json` optional `"contact_mode"` field).
/// Guides live pelvic/vaginal shaft aiming, buried-distal anti-protrusion depth clamping,
/// morph clearance separation, and thrust-impact shockwave detection without false positives
/// on foreplay, kissing, fingering, or boobjob stages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ContactMode {
    None = 0,
    Foreplay = 1,
    Oral = 2,
    Vaginal = 3,
    Anal = 4,
}

impl ContactMode {
    #[inline]
    pub fn is_pelvic_penetration(self) -> bool {
        matches!(self, Self::Vaginal | Self::Anal)
    }
}

#[derive(Clone, Debug)]
pub struct BoneTrack {
    pub bone_hash: u32,
    pub rot: Option<Vec<Quat>>,
    pub trans: Option<Vec<Vec3>>,
}

#[derive(Clone, Debug)]
pub struct ActorClip {
    pub root_offset: Vec3,
    pub root_yaw: f32,
    pub rig_kind: u16,
    pub butt_jiggle_limit_pct: Option<f32>,
    pub tracks: Vec<BoneTrack>,
}

#[derive(Clone, Debug)]
pub struct PanimClip {
    pub fps: f32,
    pub frame_count: u32,
    pub looping: bool,
    pub actors: Vec<ActorClip>,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub id: String,
    pub label: String,
    pub default_speed: f32,
    pub strip: StripLevel,
    pub penis_bend_deg: f32,
    pub oral_mouth_open: f32,
    pub oral_role: OralRole,
    pub contact_mode: ContactMode,
    pub depth_limit_m: f32,
    /// Root offsets already measured on the target rigs. Retain full-FK surface clearance.
    pub baked_alignment: bool,
    pub clip: PanimClip,
}

#[derive(Clone, Debug)]
pub struct AnimPack {
    pub id: String,
    pub name: String,
    pub anchor_type: String,
    pub first_person_pack: bool,
    pub stages: Vec<Stage>,
}

impl BoneTrack {
    /// Smooth C1 cubic interpolation across `(f_prev, f0, f1, f_next)` so 30 fps `.panim`
    /// keyframes glide naturally at 60+ fps and slow playback speeds without linear stop-start
    /// corners at thrust reversals. Exact keyframe values are hit at `alpha = 0` and `alpha = 1`.
    #[inline]
    pub fn sample_smooth(
        &self,
        f0: usize,
        f1: usize,
        alpha: f32,
        looping: bool,
    ) -> (Option<Quat>, Option<Vec3>) {
        let t = alpha.clamp(0.0, 1.0);
        let q = self.rot.as_ref().map(|v| {
            let n = v.len();
            if n <= 2 || t <= 1e-5 {
                return v[f0.min(n - 1)];
            }
            if t >= 1.0 - 1e-5 {
                return v[f1.min(n - 1)];
            }
            let i1 = f0.min(n - 1);
            let i2 = f1.min(n - 1);
            let i0 = if i1 > 0 {
                i1 - 1
            } else if looping {
                n - 1
            } else {
                0
            };
            let i3 = if i2 + 1 < n {
                i2 + 1
            } else if looping {
                0
            } else {
                n - 1
            };
            // Hemisphere-align all 4 control quaternions around `q1` before Catmull-Rom cubic blend
            // (with tension 0.5 and monotonic safety fallback on sudden >45 deg jumps).
            let q1 = v[i1];
            let align = |ref_q: Quat, cand: Quat| -> Quat {
                let d = ref_q.x * cand.x + ref_q.y * cand.y + ref_q.z * cand.z + ref_q.w * cand.w;
                if d < 0.0 {
                    Quat::new(-cand.x, -cand.y, -cand.z, -cand.w)
                } else {
                    cand
                }
            };
            let q0 = align(q1, v[i0]);
            let q2 = align(q1, v[i2]);
            let q3 = align(q2, v[i3]);
            let dot12 = q1.x * q2.x + q1.y * q2.y + q1.z * q2.z + q1.w * q2.w;
            if dot12 < 0.92 {
                // Large single-frame jump: fall back to exact spherical slerp to avoid cubic overshoot.
                return q1.slerp(q2, t);
            }
            let t2 = t * t;
            let t3 = t2 * t;
            let w0 = -0.5 * t3 + t2 - 0.5 * t;
            let w1 = 1.5 * t3 - 2.5 * t2 + 1.0;
            let w2 = -1.5 * t3 + 2.0 * t2 + 0.5 * t;
            let w3 = 0.5 * t3 - 0.5 * t2;
            Quat::new(
                q0.x * w0 + q1.x * w1 + q2.x * w2 + q3.x * w3,
                q0.y * w0 + q1.y * w1 + q2.y * w2 + q3.y * w3,
                q0.z * w0 + q1.z * w1 + q2.z * w2 + q3.z * w3,
                q0.w * w0 + q1.w * w1 + q2.w * w2 + q3.w * w3,
            )
            .normalize()
        });
        let pos = self.trans.as_ref().map(|v| {
            let n = v.len();
            if n <= 2 || t <= 1e-5 {
                return v[f0.min(n - 1)];
            }
            if t >= 1.0 - 1e-5 {
                return v[f1.min(n - 1)];
            }
            let i1 = f0.min(n - 1);
            let i2 = f1.min(n - 1);
            let i0 = if i1 > 0 {
                i1 - 1
            } else if looping {
                n - 1
            } else {
                0
            };
            let i3 = if i2 + 1 < n {
                i2 + 1
            } else if looping {
                0
            } else {
                n - 1
            };
            let p0 = v[i0];
            let p1 = v[i1];
            let p2 = v[i2];
            let p3 = v[i3];
            let t2 = t * t;
            let t3 = t2 * t;
            let w0 = -0.5 * t3 + t2 - 0.5 * t;
            let w1 = 1.5 * t3 - 2.5 * t2 + 1.0;
            let w2 = -1.5 * t3 + 2.0 * t2 + 0.5 * t;
            let w3 = 0.5 * t3 - 0.5 * t2;
            Vec3::new(
                p0.x * w0 + p1.x * w1 + p2.x * w2 + p3.x * w3,
                p0.y * w0 + p1.y * w1 + p2.y * w2 + p3.y * w3,
                p0.z * w0 + p1.z * w1 + p2.z * w2 + p3.z * w3,
            )
        });
        (q, pos)
    }
}

impl PanimClip {}

fn rd_u16(b: &[u8], o: &mut usize) -> Result<u16, String> {
    if *o + 2 > b.len() {
        return Err("unexpected EOF reading u16".into());
    }
    let v = u16::from_le_bytes([b[*o], b[*o + 1]]);
    *o += 2;
    Ok(v)
}

fn rd_u32(b: &[u8], o: &mut usize) -> Result<u32, String> {
    if *o + 4 > b.len() {
        return Err("unexpected EOF reading u32".into());
    }
    let v = u32::from_le_bytes([b[*o], b[*o + 1], b[*o + 2], b[*o + 3]]);
    *o += 4;
    Ok(v)
}

fn rd_f32(b: &[u8], o: &mut usize) -> Result<f32, String> {
    Ok(f32::from_bits(rd_u32(b, o)?))
}

/// Parses a binary `.panim` file emitted by `tools/panim/compile_pack.py`.
pub fn parse_panim(data: &[u8]) -> Result<PanimClip, String> {
    if data.len() < 32 || &data[0..4] != PANIM_MAGIC {
        return Err("invalid PANM header".into());
    }
    let mut o = 4usize;
    let version = rd_u16(data, &mut o)?;
    if version != PANIM_VERSION {
        return Err(format!("unsupported panim version {version}"));
    }
    let flags = rd_u16(data, &mut o)?;
    let fps = rd_f32(data, &mut o)?;
    let frame_count = rd_u32(data, &mut o)?;
    let actor_count = rd_u16(data, &mut o)? as usize;
    let _res = rd_u16(data, &mut o)?;
    let _total_tracks = rd_u32(data, &mut o)?;
    let _duration = rd_f32(data, &mut o)?;
    let _res2 = rd_u32(data, &mut o)?;

    if frame_count == 0 || frame_count > 100_000 || actor_count == 0 || actor_count > 4 {
        return Err(format!(
            "invalid panim counts: frames={frame_count}, actors={actor_count}"
        ));
    }

    let mut actors = Vec::with_capacity(actor_count);
    for _ in 0..actor_count {
        let ox = rd_f32(data, &mut o)?;
        let oy = rd_f32(data, &mut o)?;
        let oz = rd_f32(data, &mut o)?;
        let yaw = rd_f32(data, &mut o)?;
        let track_count = rd_u16(data, &mut o)? as usize;
        let rig_kind = rd_u16(data, &mut o)?;
        let _r0 = rd_u32(data, &mut o)?;
        let _r1 = rd_u32(data, &mut o)?;
        let _r2 = rd_u32(data, &mut o)?;

        let mut tracks = Vec::with_capacity(track_count);
        for _ in 0..track_count {
            let bone_hash = rd_u32(data, &mut o)?;
            if o + 4 > data.len() {
                return Err("unexpected EOF in track header".into());
            }
            let channels = data[o];
            o += 4;
            let rot = if channels & 1 != 0 {
                let mut v = Vec::with_capacity(frame_count as usize);
                for _ in 0..frame_count {
                    let x = rd_f32(data, &mut o)?;
                    let y = rd_f32(data, &mut o)?;
                    let z = rd_f32(data, &mut o)?;
                    let w = rd_f32(data, &mut o)?;
                    v.push(Quat::new(x, y, z, w).normalize());
                }
                Some(v)
            } else {
                None
            };
            let trans = if channels & 2 != 0 {
                let mut v = Vec::with_capacity(frame_count as usize);
                for _ in 0..frame_count {
                    let x = rd_f32(data, &mut o)?;
                    let y = rd_f32(data, &mut o)?;
                    let z = rd_f32(data, &mut o)?;
                    v.push(Vec3::new(x, y, z));
                }
                Some(v)
            } else {
                None
            };
            tracks.push(BoneTrack {
                bone_hash,
                rot,
                trans,
            });
        }
        actors.push(ActorClip {
            root_offset: Vec3::new(ox, oy, oz),
            root_yaw: yaw,
            rig_kind,
            butt_jiggle_limit_pct: None,
            tracks,
        });
    }

    Ok(PanimClip {
        fps,
        frame_count,
        looping: (flags & 1) != 0,
        actors,
    })
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleExW(
        flags: u32,
        module_name: *const c_void,
        out_module: *mut *mut c_void,
    ) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, buf: *mut u16, size: u32) -> u32;
}

const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;
const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;

/// Returns the directory holding the binary (`visf_vise.dll` or `larp.exe`) containing this module.
fn self_module_dir() -> Option<PathBuf> {
    let mut hmod: *mut c_void = std::ptr::null_mut();
    let ok = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            self_module_dir as *const () as *const c_void,
            &mut hmod,
        )
    };
    if ok == 0 || hmod.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    PathBuf::from(String::from_utf16_lossy(&buf[..n]))
        .parent()
        .map(PathBuf::from)
}

/// Returns true if `dir` is a directory containing at least one `<pack>/pack.json`.
fn has_any_pack(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .any(|p| p.is_dir() && p.join("pack.json").is_file())
}

fn push_pack_candidates_for_dir(out: &mut Vec<PathBuf>, base_dir: &Path) {
    if let Some(parent) = base_dir.parent() {
        let p = parent.join("mods").join("intimacy").join("packs");
        if !out.contains(&p) {
            out.push(p);
        }
    }
    let p_direct = base_dir.join("mods").join("intimacy").join("packs");
    if !out.contains(&p_direct) {
        out.push(p_direct);
    }
    if let Some(parent) = base_dir.parent() {
        let p_packs = parent.join("packs");
        if !out.contains(&p_packs) {
            out.push(p_packs);
        }
    }
    let p_local_packs = base_dir.join("packs");
    if !out.contains(&p_local_packs) {
        out.push(p_local_packs);
    }
}

/// Ordered candidate directories where drop-in `.panim` packs may live across standard (`bin\larp.exe`),
/// flat (`larp.exe` in LARP root), and DLL-relative installs.
pub fn packs_dir_candidates() -> Vec<PathBuf> {
    let explicit = std::env::var("VISE_PACKS_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(|value| PathBuf::from(value.trim()));
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from));
    pack_candidates(
        explicit,
        crate::vise::data_dir(),
        exe_dir.as_deref(),
        self_module_dir().as_deref(),
    )
}

fn pack_candidates(
    explicit: Option<PathBuf>,
    data_dir: Option<&Path>,
    exe_dir: Option<&Path>,
    dll_dir: Option<&Path>,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(path) = explicit {
        out.push(path);
    }
    if let Some(dir) = data_dir {
        out.push(dir.join("packs"));
        return out;
    }
    if let Some(exe_dir) = exe_dir {
        push_pack_candidates_for_dir(&mut out, exe_dir);
    }
    if let Some(dll_dir) = dll_dir {
        push_pack_candidates_for_dir(&mut out, dll_dir);
    }
    out
}

fn first_populated_packs_dir(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|p| p.is_dir() && has_any_pack(p))
        .cloned()
}

/// Canonical expected packs path (`<larp_root>\mods\intimacy\packs`) for error messages.
pub fn expected_packs_dir_hint() -> PathBuf {
    let base = self_module_dir()
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(PathBuf::from))
        })
        .map(|d| {
            if d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) {
                d.parent().map(PathBuf::from).unwrap_or(d)
            } else {
                d
            }
        })
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("mods").join("intimacy").join("packs")
}

/// Minimal zero-dependency extractor for string fields inside a flat JSON object slice.
fn json_str_field(obj: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut esc = false;
    for ch in after[1..].chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn json_bool_field(obj: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\"");
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with("true") {
        Some(true)
    } else if after.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn json_f32_field(obj: &str, key: &str) -> Option<f32> {
    let needle = format!("\"{key}\"");
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(after.len());
    after[..end].parse::<f32>().ok()
}

fn json_vec3_field(obj: &str, key: &str) -> Option<Vec3> {
    let needle = format!("\"{key}\"");
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('[') {
        return None;
    }
    let close = after.find(']')?;
    let mut vals = [0.0f32; 3];
    let mut count = 0usize;
    for part in after[1..close].split(',') {
        if count >= 3 {
            return None;
        }
        vals[count] = part.trim().parse::<f32>().ok()?;
        count += 1;
    }
    if count == 3 {
        Some(Vec3::new(vals[0], vals[1], vals[2]))
    } else {
        None
    }
}

/// Splits top-level `{ ... }` objects inside the `"stages": [ ... ]` array.
fn split_stage_objects(manifest: &str) -> Vec<&str> {
    let Some(sp) = manifest.find("\"stages\"") else {
        return Vec::new();
    };
    let rest = &manifest[sp..];
    let Some(lb) = rest.find('[') else {
        return Vec::new();
    };
    let arr = &rest[lb + 1..];
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = None;
    let mut in_str = false;
    let mut esc = false;
    for (idx, b) in arr.bytes().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => {
                if depth == 0 {
                    start = Some(idx);
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = start.take() {
                        out.push(&arr[s..=idx]);
                    }
                }
            }
            b']' if depth == 0 => break,
            _ => {}
        }
    }
    out
}

// Order follows the runtime slots, so both mixed trios start with the existing M/F pair.
pub(crate) fn check_cast(anchor: &str, actors: &[ActorClip]) -> bool {
    let expected: &[u16] = match anchor {
        "trio_mff" => &[0, 1, 1],
        "trio_mmf" => &[0, 1, 0],
        "trio_fff" => &[1, 1, 1],
        "pair_ff" => &[1, 1],
        _ => return actors.len() == 2,
    };
    actors
        .iter()
        .map(|a| a.rig_kind)
        .eq(expected.iter().copied())
}

/// Loads one pack folder (`pack.json` + referenced `.panim` files).
pub fn load_pack_dir(dir: &Path) -> Result<AnimPack, String> {
    let manifest_path = dir.join("pack.json");
    let text = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("reading {}: {e}", manifest_path.display()))?;
    let id = json_str_field(&text, "id").unwrap_or_else(|| {
        dir.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    let name = json_str_field(&text, "name").unwrap_or_else(|| id.clone());
    let anchor_type = json_str_field(&text, "anchor_type").unwrap_or_else(|| "bed".to_owned());
    let header_slice = text
        .find("\"stages\"")
        .map_or(text.as_str(), |i| &text[..i]);
    let first_person_pack = json_bool_field(header_slice, "first_person_pack").unwrap_or(false);

    let mut stages = Vec::new();
    for obj in split_stage_objects(&text) {
        let Some(file) = json_str_field(obj, "file") else {
            continue;
        };
        let panim_path = dir.join(&file);
        let bytes =
            fs::read(&panim_path).map_err(|e| format!("reading {}: {e}", panim_path.display()))?;
        let mut clip = parse_panim(&bytes)?;
        if !check_cast(&anchor_type, &clip.actors) {
            return Err(format!(
                "{file} does not match the actor count or rig order for {anchor_type}"
            ));
        }
        if let Some(third) = clip.actors.get_mut(2) {
            if let Some(offset) = json_vec3_field(obj, "actor2_offset") {
                third.root_offset = third.root_offset.add(offset);
            }
            if let Some(deg) = json_f32_field(obj, "actor2_yaw_deg") {
                third.root_yaw += deg.to_radians();
            }
        }
        if let Some(actor) = clip.actors.get_mut(1) {
            actor.butt_jiggle_limit_pct = json_f32_field(obj, "butt_jiggle_limit_pct")
                .filter(|pct| pct.is_finite() && *pct >= 0.0);
        }
        if let Some(off0) = json_vec3_field(obj, "actor0_offset") {
            if let Some(a0) = clip.actors.get_mut(0) {
                a0.root_offset = a0.root_offset.add(off0);
            }
        }
        if let Some(off1) = json_vec3_field(obj, "actor1_offset") {
            if let Some(a1) = clip.actors.get_mut(1) {
                a1.root_offset = a1.root_offset.add(off1);
            }
        }
        if let Some(yaw0_deg) = json_f32_field(obj, "actor0_yaw_deg") {
            if let Some(a0) = clip.actors.get_mut(0) {
                a0.root_yaw += yaw0_deg.to_radians();
            }
        }
        if let Some(yaw1_deg) = json_f32_field(obj, "actor1_yaw_deg") {
            if let Some(a1) = clip.actors.get_mut(1) {
                a1.root_yaw += yaw1_deg.to_radians();
            }
        }
        let sid = json_str_field(obj, "id").unwrap_or_else(|| file.clone());
        let label = json_str_field(obj, "label").unwrap_or_else(|| sid.clone());
        let default_speed = json_f32_field(obj, "default_speed")
            .unwrap_or(1.0)
            .clamp(0.25, 3.0);
        let penis_bend_deg = json_f32_field(obj, "penis_bend_deg")
            .unwrap_or(0.0)
            .clamp(-45.0, 45.0);
        let sid_l = sid.to_ascii_lowercase();
        let lbl_l = label.to_ascii_lowercase();
        let inferred_m2f = sid_l.contains("cunnilingus")
            || lbl_l.contains("cunnilingus")
            || sid_l.contains("facesit")
            || lbl_l.contains("facesit")
            || sid_l.contains("face_sit")
            || lbl_l.contains("face sit")
            || sid_l.contains("licking_pussy")
            || lbl_l.contains("eating out")
            || lbl_l.contains("pussy lick");
        let inferred_69 =
            sid_l.contains("69") || lbl_l.contains("69") || sid_l.contains("sixtynine");
        let inferred_f2m = !inferred_m2f
            && !inferred_69
            && (sid_l.contains("oral")
                || lbl_l.contains("oral")
                || sid_l.contains("blowjob")
                || lbl_l.contains("blowjob")
                || sid_l.contains("deepthroat")
                || lbl_l.contains("deepthroat")
                || sid_l.contains("facefuck")
                || lbl_l.contains("facefuck")
                || sid_l.contains("hj_lick"));
        let default_oral = if inferred_f2m || inferred_m2f || inferred_69 {
            1.0
        } else {
            0.0
        };
        let oral_mouth_open = json_f32_field(obj, "oral_mouth_open")
            .unwrap_or(default_oral)
            .clamp(0.0, 1.5);
        let oral_role = match json_str_field(obj, "oral_role").as_deref() {
            Some("none") => OralRole::None,
            Some("female_to_male") => OralRole::FemaleToMale,
            Some("male_to_female") => OralRole::MaleToFemale,
            Some("mutual_69") => OralRole::Mutual69,
            _ if inferred_69 => OralRole::Mutual69,
            _ if inferred_m2f => OralRole::MaleToFemale,
            _ if oral_mouth_open > 0.005 => OralRole::FemaleToMale,
            _ => OralRole::None,
        };
        let is_anal = sid_l.contains("anal") || lbl_l.contains("anal");
        let is_explicit_penetration = sid_l.contains("missionary")
            || lbl_l.contains("missionary")
            || sid_l.contains("cowgirl")
            || lbl_l.contains("cowgirl")
            || sid_l.contains("doggy")
            || lbl_l.contains("doggy")
            || sid_l.contains("spoon")
            || lbl_l.contains("spoon")
            || sid_l.contains("ride")
            || lbl_l.contains("ride")
            || sid_l.contains("riding")
            || lbl_l.contains("riding")
            || sid_l.contains("mating")
            || sid_l.contains("amazon")
            || sid_l.contains("prone")
            || sid_l.contains("lotus")
            || sid_l.contains("behind")
            || sid_l.contains("leg_up")
            || sid_l.contains("bent_over")
            || sid_l.contains("pinned")
            || sid_l.contains("wheelbarrow")
            || sid_l.contains("carry")
            || sid_l.contains("standing_face")
            || sid_l.contains("wall_face")
            || sid_l.contains("seated_sex")
            || sid_l.contains("bedtime")
            || sid_l.contains("side_by_side")
            || sid_l.contains("sideways");
        let is_foreplay_only = !is_explicit_penetration
            && (sid_l.contains("boobjob")
                || lbl_l.contains("boobjob")
                || sid_l.contains("titjob")
                || sid_l.contains("handjob")
                || lbl_l.contains("handjob")
                || sid_l.contains("kiss")
                || lbl_l.contains("kiss")
                || sid_l.contains("foreplay")
                || lbl_l.contains("foreplay")
                || sid_l.contains("caress")
                || lbl_l.contains("caress")
                || sid_l.contains("nipple")
                || lbl_l.contains("nipple")
                || sid_l.contains("finger")
                || lbl_l.contains("finger")
                || sid_l.contains("clit")
                || lbl_l.contains("clit")
                || sid_l.contains("seduction")
                || lbl_l.contains("seduction"));
        let contact_mode = match json_str_field(obj, "contact_mode").as_deref() {
            Some("none") => ContactMode::None,
            Some("foreplay") | Some("kiss") | Some("breast") => ContactMode::Foreplay,
            Some("oral") => ContactMode::Oral,
            Some("anal") => ContactMode::Anal,
            Some("vaginal") => ContactMode::Vaginal,
            _ if oral_role != OralRole::None => ContactMode::Oral,
            _ if is_anal => ContactMode::Anal,
            _ if is_foreplay_only => ContactMode::Foreplay,
            _ => ContactMode::Vaginal,
        };
        let default_depth = match contact_mode {
            ContactMode::Oral => 0.110,
            ContactMode::Vaginal | ContactMode::Anal => 0.145,
            _ => 0.145,
        };
        let depth_limit_m = json_f32_field(obj, "depth_limit_m")
            .unwrap_or(default_depth)
            .clamp(0.06, 0.24);
        let strip = match json_str_field(obj, "strip").as_deref() {
            Some("none") => StripLevel::None,
            Some("bottoms") => StripLevel::BottomsOnly,
            Some("bikini") => StripLevel::Bikini,
            Some("top") => StripLevel::Top,
            _ => StripLevel::Full,
        };
        stages.push(Stage {
            id: sid,
            label,
            default_speed,
            strip,
            penis_bend_deg,
            oral_mouth_open,
            oral_role,
            contact_mode,
            depth_limit_m,
            baked_alignment: json_bool_field(obj, "baked_alignment").unwrap_or(false),
            clip,
        });
    }
    if stages.is_empty() {
        return Err(format!(
            "{}: no valid stages loaded",
            manifest_path.display()
        ));
    }
    Ok(AnimPack {
        id,
        name,
        anchor_type,
        first_person_pack,
        stages,
    })
}

/// Loads all external `.panim` animation packs from `packs_dir()`.
/// Never falls back to a broken partial-skeleton placeholder — if zero packs are found, logs the
/// exact expected path and searched candidates so the user can fix their install cleanly.
pub fn load_all_packs() -> Vec<AnimPack> {
    let mut packs = Vec::new();
    let candidates = packs_dir_candidates();
    if let Some(dir) = first_populated_packs_dir(&candidates) {
        if let Ok(entries) = fs::read_dir(&dir) {
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_dir() && p.join("pack.json").is_file())
                .collect();
            dirs.sort();
            for p in dirs {
                match load_pack_dir(&p) {
                    Ok(pack) => {
                        tracing::info!(
                            "intimacy: loaded pack '{}' ({} stages) from {}",
                            pack.id,
                            pack.stages.len(),
                            p.display()
                        );
                        packs.push(pack);
                    }
                    Err(e) => tracing::warn!("intimacy: skipped pack {}: {e}", p.display()),
                }
            }
        }
    }
    if packs.is_empty() {
        let searched = candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(" | ");
        tracing::error!(
            "intimacy: NO .panim animation packs found! Expected packs in '{}' (searched: {}). Extract the full VISF zip (including mods\\intimacy\\packs\\) into your LARP folder or reinstall the VISF plugin.",
            expected_packs_dir_hint().display(),
            searched,
        );
    } else {
        // Keep `mandy_bedroom_core` as Jason's default Pack 0 (3rd-person Orbit), place
        // `sfm_pov_pack` next for effortless pack-switch / swipe testing, and keep
        // `lucia_pleasure_bed` as Lucia's default Pack (first `lucia_*` pack).
        packs.sort_by_key(|p| match p.id.as_str() {
            "mandy_bedroom_core" => 0u8,
            "sfm_pov_pack" => 1u8,
            "lucia_pleasure_bed" => 2u8,
            "lucia_femdom_riding" => 3u8,
            id if id.starts_with("lucia_") => 4u8,
            _ => 5u8,
        });
    }
    packs
}
