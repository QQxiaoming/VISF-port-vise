//! Pause-menu settings registration for the intimacy mod.
//!
//! Every entry is surfaced through `crate::vise::switches`; toggle keys and choice labels
//! deliberately carry a human-readable prefix (`KB+M:` / `Controller:`) so they stay grouped.

use super::*;

pub(crate) fn register_switches() {
    const JIGGLE_STRENGTH_STEP: i32 = 5;
    use crate::vise::switches::{
        Choice, Slider, Switch, register, register_choice, register_slider,
    };

    register(Switch {
        group: "Intimacy",
        key: "intimacy.escort_dance",
        label: "Pole Dance & Street Twerk (Lucia)",
        help: "Let Lucia/Mandy/Vicki dance on real stripper poles (~INPUT_CONTEXT_X~) and street-twerk on foot (hold RMB + F / LT + Y).",
        get: escort::enabled,
        set: escort::set_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.escort_solicit",
        label: "Street Escort Solicitation",
        help: "When Lucia twerks outdoors by a road, a passing male NPC driver can pull up, negotiate a rate, drive to a secluded spot, engage in car sex, and pay real Wallet cash.",
        get: escort::solicit_enabled,
        set: escort::set_solicit_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.ambient_propositions",
        label: "Ambient NPC Propositions",
        help: "Off by default. In free roam, men can approach Lucia in clubs or on the street. Women can approach Jason in clubs.",
        get: ambient::enabled,
        set: ambient::set_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.person_capture_debug",
        label: "Debug: Capture Person Resources",
        help: "Off by default. Debug tool: while aiming at a person as Lucia, show the 'Capture Person Resources' prompt (INPUT_CONTEXT_B) and append model and animation data to <VISF data dir>/captured-persons.log.",
        get: person_capture::enabled,
        set: person_capture::set_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.strip_club_job",
        label: "Strip Club Job (The Jack of Hearts)",
        help: "Let Lucia/Mandy/Vicki clock in at The Jack of Hearts, perform stage pole shifts for live patron crowd tips, invite customers to native VIP lap dances, and offer VISF VIP happy endings for real Wallet cash.",
        get: strip_club::enabled,
        set: strip_club::set_enabled,
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.lucia_fappages_mode",
        label: "Lucia Fappages Mode",
        help: "Choose whether Lucia's Fappages app lists her as an escort/dancer taking paying apartment incall clients (earn cash + 3D tips) or hires male escorts (pay cash).",
        values: || {
            vec![
                "Take Paying Clients (Earn Cash)".to_owned(),
                "Hire Male Escorts (Pay Cash)".to_owned(),
            ]
        },
        get: fappages::lucia_fappages_mode_choice,
        set: fappages::set_lucia_fappages_mode_choice,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.finishers",
        label: "Scene Finishers (Climax + Recovery)",
        help: "End Scene plays a build-up, shakes, authored climax animation (assets/climax) and recovery before ending; press Skip Animation to end early.",
        get: finisher::enabled,
        set: finisher::set_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.mandy_sink",
        label: "Mandy Sink Mission Hook",
        help: "Offer to stay with Mandy after fixing her sink (COM_KBOS_NEIGHB) instead of Jason rejecting her.",
        get: mandy_sink::trigger_enabled,
        set: mandy_sink::set_trigger_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.free_scene_movement",
        label: "Free Scene Movement",
        help: "Allow whole-scene movement through walls, furniture and floors. Use Reset Position to return. Off by default.",
        get: || FREE_SCENE_MOVEMENT.load(Ordering::Relaxed),
        set: |on| {
            if FREE_SCENE_MOVEMENT.swap(on, Ordering::AcqRel)
                && !on
                && SCENE_ACTIVE.load(Ordering::Acquire)
            {
                RESET_FREE_MOVE.store(true, Ordering::Release);
            }
        },
    });
    // Kino141 fork: custom sound effects + butt smack + oral sounds.
    register(Switch {
        group: "Intimacy",
        key: "intimacy.butt_smack",
        label: "Butt Smack (Y)",
        help: "Press Y alone during a scene where one partner is behind the other (doggy, reverse cowgirl, spoon): the one behind smacks the other's butt with a slap sound and glute jiggle.",
        get: animation::kino::smack_enabled,
        set: animation::kino::set_smack_enabled,
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.butt_smack_strength",
        label: "Butt Smack Strength",
        help: "How strong the butt smack swing and sound are.",
        values: animation::kino::strength_labels,
        get: animation::kino::smack_strength_idx,
        set: animation::kino::set_smack_strength_idx,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.butt_smack_volume",
        label: "Butt Smack Volume",
        help: "Slap sound volume for the Y butt smack (0 = muted, 300 = loud).",
        min: 0,
        max: 300,
        step: 5,
        legacy_on: Some(25),
        get: animation::kino::smack_volume_milli,
        set: animation::kino::set_smack_volume_milli,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.suck_sound",
        label: "Oral Sounds",
        help: "Play a random suck*.wav from the sounds folder on each inward stroke during oral stages.",
        get: animation::kino::suck_enabled,
        set: animation::kino::set_suck_enabled,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.suck_volume_v2",
        label: "Oral Sound Volume",
        help: "Volume of the suck*.wav clips played on inward oral strokes (1..100%).",
        min: 1,
        max: 100,
        step: 1,
        legacy_on: Some(5),
        get: animation::kino::suck_volume_pct,
        set: animation::kino::set_suck_volume_pct,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.slap_volume",
        label: "Thrust Slap Volume",
        help: "Volume of the thrust impact slap mixer (0 = muted, 200 = loud).",
        min: 0,
        max: 200,
        step: 5,
        legacy_on: Some(100),
        get: slap::slap_volume_milli,
        set: slap::set_slap_volume_milli,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.partner_trio",
        label: "Partner Threesome",
        help: "With your partner (Lucia/Jason) standing close by on foot, a follower's Spend Time offers Trio with your partner as the second guest; the guest pays you after a finished threesome.",
        get: companion::partner_trio_enabled,
        set: companion::set_partner_trio_enabled,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.threesome_jason_min",
        label: "Jason Trio Guest Pay (Min)",
        help: "Minimum cash the guest pays when Jason and Lucia share a threesome.",
        min: 0,
        max: 2000,
        step: 50,
        legacy_on: Some(200),
        get: companion::threesome_jason_min,
        set: companion::set_threesome_jason_min,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.threesome_jason_max",
        label: "Jason Trio Guest Pay (Max)",
        help: "Maximum cash the guest pays when Jason and Lucia share a threesome.",
        min: 0,
        max: 2000,
        step: 50,
        legacy_on: Some(500),
        get: companion::threesome_jason_max,
        set: companion::set_threesome_jason_max,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.threesome_lucia_min",
        label: "Lucia Trio Guest Pay (Min)",
        help: "Minimum cash the guest pays when Lucia and Jason share a threesome.",
        min: 0,
        max: 2000,
        step: 50,
        legacy_on: Some(200),
        get: companion::threesome_lucia_min,
        set: companion::set_threesome_lucia_min,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.threesome_lucia_max",
        label: "Lucia Trio Guest Pay (Max)",
        help: "Maximum cash the guest pays when Lucia and Jason share a threesome.",
        min: 0,
        max: 2000,
        step: 50,
        legacy_on: Some(500),
        get: companion::threesome_lucia_max,
        set: companion::set_threesome_lucia_max,
    });
    // Kino141 fork: NPC-environment interaction (witness, crowd, npc_sex).
    register(Switch {
        group: "Intimacy",
        key: "intimacy.nude_witness",
        label: "Nude Witnesses",
        help: "Off by default. Nearby clothed bystanders notice nude people, turn to stare, and some walk away.",
        get: ambient::npc_tuning::witness_enabled,
        set: |on| {
            ambient::npc_tuning::set_witness_enabled(on);
            ambient::npc::witness::set_enabled(on);
        },
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.sex_crowd",
        label: "Sex Scene Crowd",
        help: "A crowd of nearby on-foot NPCs gathers around a sex scene and cheers, then disperses when it ends.",
        get: ambient::npc_tuning::crowd_enabled,
        set: |on| {
            ambient::npc_tuning::set_crowd_enabled(on);
            ambient::npc::cheer::set_enabled(on);
        },
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.npc_sex",
        label: "Ambient NPC Sex",
        help: "Off by default. Nude NPC women near the player can be asked for sex by passing men; scenes play in the background while you keep playing. Nude Lucia can accept a man's offer.",
        get: ambient::npc_tuning::npc_sex_enabled,
        set: |on| {
            ambient::npc_tuning::set_npc_sex_enabled(on);
            ambient::npc::npc_sex::set_enabled(on);
        },
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.npc_sex_lucia_pay_min",
        label: "NPC-Asked Lucia Pay (Min)",
        help: "Minimum cash a man pays nude Lucia when she accepts his ambient offer.",
        min: 0,
        max: 1000,
        step: 10,
        legacy_on: Some(50),
        get: ambient::npc_tuning::npc_sex_lucia_pay_min,
        set: ambient::npc_tuning::set_npc_sex_lucia_pay_min,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.npc_sex_lucia_pay_max",
        label: "NPC-Asked Lucia Pay (Max)",
        help: "Maximum cash a man pays nude Lucia when she accepts his ambient offer.",
        min: 0,
        max: 1000,
        step: 10,
        legacy_on: Some(150),
        get: ambient::npc_tuning::npc_sex_lucia_pay_max,
        set: ambient::npc_tuning::set_npc_sex_lucia_pay_max,
    });
    // Kino141 fork: Lucia's stage show while playing Jason.
    register(Switch {
        group: "Intimacy",
        key: "intimacy.lucia_stage_show",
        label: "Lucia Stage Show (Jason)",
        help: "Playing Jason in a strip club with Lucia nearby: hold LT and look at a stage pole, the Delights cage or the NINE1NINE sky stage to send her up.",
        get: ambient::npc_tuning::stage_enabled,
        set: ambient::npc_tuning::set_stage_enabled,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_prompt_distance",
        label: "Stage Prompt Distance",
        help: "How close Jason must be to a stage pole, cage or sky stage to send Lucia up (cm).",
        min: 100,
        max: 320,
        step: 10,
        legacy_on: Some(200),
        get: ambient::npc_tuning::stage_prompt_cm,
        set: ambient::npc_tuning::set_stage_prompt_cm,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_pause_ms",
        label: "Stage Set Pause",
        help: "How long Lucia holds the stage before changing moves (ms).",
        min: 0,
        max: 30_000,
        step: 500,
        legacy_on: Some(5_000),
        get: ambient::npc_tuning::stage_pause_ms,
        set: ambient::npc_tuning::set_stage_pause_ms,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_watching_men",
        label: "Stage Watching Men",
        help: "Maximum number of men who gather to watch Lucia dance on stage.",
        min: 0,
        max: 4,
        step: 1,
        legacy_on: Some(4),
        get: ambient::npc_tuning::stage_men,
        set: ambient::npc_tuning::set_stage_men,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_tip_every_ms",
        label: "Stage Tip Interval",
        help: "How often patrons throw tips during Lucia's stage show (ms).",
        min: 2_000,
        max: 30_000,
        step: 500,
        legacy_on: Some(5_500),
        get: ambient::npc_tuning::stage_tip_every_ms,
        set: ambient::npc_tuning::set_stage_tip_every_ms,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_tip_usd",
        label: "Stage Tip Amount",
        help: "Cash per patron tip during Lucia's stage show ($).",
        min: 50,
        max: 250,
        step: 5,
        legacy_on: Some(75),
        get: ambient::npc_tuning::stage_tip_usd,
        set: ambient::npc_tuning::set_stage_tip_usd,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_jason_hype_percent",
        label: "Jason Hype Bonus",
        help: "Extra crowd tip bonus percentage when Jason is watching Lucia dance.",
        min: 0,
        max: 300,
        step: 10,
        legacy_on: Some(50),
        get: ambient::npc_tuning::stage_hype_bonus_pct,
        set: ambient::npc_tuning::set_stage_hype_bonus_pct,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.stage_hype_range_m",
        label: "Jason Hype Range",
        help: "How close Jason must be to the stage to earn the hype bonus (m).",
        min: 1,
        max: 15,
        step: 1,
        legacy_on: Some(4),
        get: ambient::npc_tuning::stage_hype_range_m,
        set: ambient::npc_tuning::set_stage_hype_range_m,
    });
    // Kino141 fork: finished-scene rewards & relationship boost.
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pay_tier",
        label: "Jason's Cut (Free Scenes)",
        help: "With Jason Pays off, free finished encounters pay the player this much based on scene length. Escort, club, trio and NPC-asked scenes keep their own payouts.",
        values: || interaction::rewards::PayTier::labels(),
        get: interaction::rewards::pay_tier_idx,
        set: interaction::rewards::set_pay_tier_idx,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.jason_pays",
        label: "Jason Pays for Encounters",
        help: "When on, Jason pays for free encounters, dates and flirt pickups instead of earning Jason's Cut. Off by default.",
        get: interaction::rewards::jason_pays,
        set: interaction::rewards::set_jason_pays,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.relationship_boost",
        label: "Relationship Boost",
        help: "How much a finished scene raises the Jason/Lucia relationship score.",
        min: 0,
        max: 25,
        step: 1,
        legacy_on: Some(3),
        get: interaction::rewards::relationship_boost,
        set: interaction::rewards::set_relationship_boost,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.min_scene_secs",
        label: "Min Scene for Pay",
        help: "Shortest finished scene that still earns a reward (seconds).",
        min: 0,
        max: 60,
        step: 5,
        legacy_on: Some(10),
        get: interaction::rewards::min_scene_secs,
        set: interaction::rewards::set_min_scene_secs,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.full_pay_scene_secs",
        label: "Full Pay Scene Duration",
        help: "Scene length at which the full payout is reached (seconds).",
        min: 30,
        max: 600,
        step: 30,
        legacy_on: Some(300),
        get: interaction::rewards::full_pay_scene_secs,
        set: interaction::rewards::set_full_pay_scene_secs,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.partner_prompts",
        label: "Jason & Lucia Prompts",
        help: "Show Spend Time, furniture, wall and car prompts between Jason and Lucia. Turning this off keeps Send Home, manual shortcuts and other contacts available.",
        get: companion::partner_prompts_enabled,
        set: companion::set_partner_prompts_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.safehouse_interactions",
        label: "Apartment Furniture Prompts",
        help: "Show contextual intimacy prompts on apartment & safehouse beds, couches, chairs, tables, counters, and walls (turn OFF to keep only Spend Time, cars/outdoors, and native bed/couch/TV prompts).",
        get: companion::safehouse_interactions_enabled,
        set: companion::set_safehouse_interactions_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.auto_undress",
        label: "Auto Undress Actors",
        help: "Automatically strip clothing layers defined by each stage, add Mandy's nude body pieces, and restore original outfits on exit.",
        get: || AUTO_UNDRESS.load(Ordering::Relaxed),
        set: |on| AUTO_UNDRESS.store(on, Ordering::Relaxed),
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.erect_pose",
        label: "Male Genital Rig Posing",
        help: "Pose Jason's embedded MH_C_PenisBase..Tip bones upright during active scenes (Numpad 1/3 adjusts angle live).",
        get: skeleton::erect_enabled,
        set: skeleton::set_erect_enabled,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.breast_physics",
        label: "Breast Physics Strength",
        help: "Jiggle strength applied to breast bones during scenes.",
        min: skeleton::JIGGLE_STRENGTH_MIN,
        max: skeleton::JIGGLE_STRENGTH_MAX,
        step: JIGGLE_STRENGTH_STEP,
        legacy_on: Some(skeleton::JIGGLE_STRENGTH_DEFAULT),
        get: skeleton::breast_jiggle_strength,
        set: skeleton::set_breast_jiggle_strength,
    });
    register_slider(Slider {
        group: "Intimacy",
        key: "intimacy.butt_physics",
        label: "Butt Physics Strength",
        help: "Jiggle strength applied to glute bones during scenes.",
        min: skeleton::JIGGLE_STRENGTH_MIN,
        max: skeleton::JIGGLE_STRENGTH_MAX,
        step: JIGGLE_STRENGTH_STEP,
        legacy_on: Some(skeleton::JIGGLE_STRENGTH_DEFAULT),
        get: skeleton::butt_jiggle_strength,
        set: skeleton::set_butt_jiggle_strength,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.auto_size_align",
        label: "Auto Size & Clip Alignment",
        help: "Live VICBBE/OBody-aware torso/limb clearance, vaginal/oral shaft aiming, and anti-protrusion depth guard.",
        get: skeleton::auto_size_align_enabled,
        set: skeleton::set_auto_size_align_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.scene_camera",
        label: "Scene Orbit & POV Camera",
        help: "Allow F6 / L1+R1 / LB+RB to cycle Free Orbit, Jason POV, Mandy POV, and Close-Up camera angles during scenes.",
        get: camera::enabled,
        set: camera::set_enabled,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.scene_toasts",
        label: "Scene Status Notifications",
        help: "Show on-screen popups when starting a scene or switching stage, camera/POV, speed, or outfit (turn OFF for a clean HUD).",
        get: || SCENE_TOASTS.load(Ordering::Relaxed),
        set: |on| SCENE_TOASTS.store(on, Ordering::Relaxed),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.vocal_intensity",
        label: "Vocal Intensity",
        help: "Soft keeps the original voices. Normal adds occasional screams and grunts as scenes heat up. Wild adds them early and more often.",
        values: || {
            audio::VocalIntensity::labels()
                .iter()
                .map(|&s| s.to_owned())
                .collect()
        },
        get: audio::vocal_intensity_idx,
        set: audio::set_vocal_intensity_idx,
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.flirt",
        label: "Club & Street Flirting (Jason)",
        help: "Show native Flirt prompts on women in Vice City clubs & on the streets — smooth or bold lines with real rejection odds; take her home if she's into you!",
        get: || flirt::is_enabled(),
        set: |on| flirt::set_enabled(on),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.flirt_difficulty",
        label: "Flirt Rejection Chance",
        help: "Adjust how often club & street women reject Jason's flirting (Pester dating app matches NEVER reject).",
        values: || {
            flirt::FlirtDifficulty::labels()
                .iter()
                .map(|&s| s.to_owned())
                .collect()
        },
        get: || flirt::difficulty_idx(),
        set: |i| flirt::set_difficulty_idx(i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.rumble_level",
        label: "Controller Rumble",
        help: "Vibration strength (Off / Low / Medium / High) for thrust impacts, scene start, stage switches, and Flirt accepts across DualSense, Xbox, and Bluetooth controllers.",
        values: || RUMBLE_NAMES.iter().map(|&s| s.to_owned()).collect(),
        get: || RUMBLE_CHOICE.load(Ordering::Acquire),
        set: |i| RUMBLE_CHOICE.store(i.min(RUMBLE_NAMES.len() - 1), Ordering::Release),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.dismiss_all_followers",
        label: "Dismiss All Followers",
        help: "Immediately dismiss your active companion and remove ALL NPC followers from the player's group.",
        values: || {
            vec![
                "Ready (Step Right to Dismiss)".to_owned(),
                "Dismissing All Followers...".to_owned(),
            ]
        },
        get: || usize::from(companion::is_dismiss_all_pending()),
        set: |i| {
            if i == 1 {
                if is_scene_active() {
                    stop_scene("dismiss all followers");
                }
                companion::request_dismiss_all_followers();
            }
        },
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.ds_haptics",
        label: "DualSense HD Haptics",
        help: "Strength of 48 kHz DualSense USB voice-coil haptic feedback synced to scene rhythm and stage transitions.",
        values: || HAPTICS_NAMES.iter().map(|&s| s.to_owned()).collect(),
        get: || DS_HAPTICS_CHOICE.load(Ordering::Acquire),
        set: |i| {
            DS_HAPTICS_CHOICE.store(i.min(HAPTICS_NAMES.len() - 1), Ordering::Release);
            apply_haptics_setting();
        },
    });
    register(Switch {
        group: "Intimacy",
        key: "intimacy.ds_triggers",
        label: "DualSense Adaptive Triggers",
        help: "Drives L2/R2 adaptive trigger feedback during active Intimacy scenes on PlayStation DualSense controllers.",
        get: || DS_TRIGGERS_ON.load(Ordering::Acquire),
        set: |on| {
            DS_TRIGGERS_ON.store(on, Ordering::Release);
            if !on {
                dualsense::update_triggers(rva::base(), dualsense::IntimacyTriggerState::Off);
            }
        },
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pack",
        label: "Animation Pack",
        help: "Choose which drop-in animation pack from mods/intimacy/packs/ plays when a scene starts.",
        values: || {
            let Ok(g) = packs().lock() else {
                return vec!["default".into()];
            };
            if g.is_empty() {
                return vec!["MISSING! Extract mods/intimacy/packs/".into()];
            }
            g.iter()
                .map(|p| {
                    crate::vise::i18n::translate("{name} ({count} stages)")
                        .replace("{count}", &p.stages.len().to_string())
                        .replace("{name}", crate::vise::i18n::translate(&p.name))
                })
                .collect()
        },
        get: || SELECTED_PACK.load(Ordering::Relaxed),
        set: |i| {
            SELECTED_PACK.store(i, Ordering::Relaxed);
            SELECTED_STAGE.store(0, Ordering::Relaxed);
        },
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.device_view",
        label: "Show Keybinds",
        help: "Shows only keyboard & mouse binds or only controller binds. Does not change presets or intimacy-keys.ini.",
        values: || vec!["Keyboard & Mouse".to_owned(), "Controller".to_owned()],
        get: device_view_get,
        set: device_view_set,
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_preset",
        label: "KB+M Preset",
        help: "Switch all VISF keyboard & mouse binds at once (Default, TKL/60% without Numpad, VODKA-compatible aliases, or Custom in intimacy-keys.ini).",
        values: || {
            vec![
                keybinds::Preset::Default.label().to_owned(),
                keybinds::Preset::Tkl.label().to_owned(),
                keybinds::Preset::VodkaSafe.label().to_owned(),
                keybinds::Preset::VodkaTkl.label().to_owned(),
                keybinds::Preset::Custom.label().to_owned(),
            ]
        },
        get: || keybinds::current().preset as usize,
        set: |i| keybinds::apply_preset(keybinds::Preset::from_choice_idx(i)),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.controller_swap",
        label: "Controller Preset",
        help: "Switch all VISF controller binds at once (Standard L1/LB Actions & R1/RB Move, Swapped R1/RB Actions & L1/LB Move, or Custom in intimacy-keys.ini). Supports Xbox and PlayStation DualSense.",
        values: || {
            vec![
                "Standard (L1/LB Actions / R1/RB Move)".to_owned(),
                "Swapped (R1/RB Actions / L1/LB Move)".to_owned(),
                "Custom (intimacy-keys.ini)".to_owned(),
            ]
        },
        get: || match keybinds::current().detect_pad_preset() {
            "standard" => 0,
            "swapped" => 1,
            _ => 2,
        },
        set: |i| match i {
            0 => keybinds::set_controller_swap(false),
            1 => keybinds::set_controller_swap(true),
            _ => {}
        },
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pad_speed_up",
        label: "Pad: Speed Up",
        help: "Controller combo to increase scene playback speed.",
        values: || keybinds::pad_choice_values(keybinds::PadAction::SpeedUp),
        get: || keybinds::pad_choice_get(keybinds::PadAction::SpeedUp),
        set: |i| keybinds::pad_choice_set(keybinds::PadAction::SpeedUp, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pad_speed_down",
        label: "Pad: Speed Down",
        help: "Controller combo to decrease scene playback speed.",
        values: || keybinds::pad_choice_values(keybinds::PadAction::SpeedDown),
        get: || keybinds::pad_choice_get(keybinds::PadAction::SpeedDown),
        set: |i| keybinds::pad_choice_set(keybinds::PadAction::SpeedDown, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pad_cycle_camera",
        label: "Pad: Cycle Camera",
        help: "Controller combo to cycle Orbit / POV / Close-Up camera angles.",
        values: || keybinds::pad_choice_values(keybinds::PadAction::CycleCamera),
        get: || keybinds::pad_choice_get(keybinds::PadAction::CycleCamera),
        set: |i| keybinds::pad_choice_set(keybinds::PadAction::CycleCamera, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pad_cycle_outfit",
        label: "Pad: Cycle Outfit",
        help: "Controller combo to cycle Bikini / Top Off / Full Nude / Original Outfits.",
        values: || keybinds::pad_choice_values(keybinds::PadAction::CycleOutfit),
        get: || keybinds::pad_choice_get(keybinds::PadAction::CycleOutfit),
        set: |i| keybinds::pad_choice_set(keybinds::PadAction::CycleOutfit, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.pad_move_mod",
        label: "Pad: Move Scene (Hold)",
        help: "Controller button held with sticks/D-pad to move, lift, and rotate the whole scene.",
        values: || keybinds::pad_choice_values(keybinds::PadAction::MoveMod),
        get: || keybinds::pad_choice_get(keybinds::PadAction::MoveMod),
        set: |i| keybinds::pad_choice_set(keybinds::PadAction::MoveMod, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_quick_start",
        label: "Debug: KB+M: Quick Start",
        help: "Debug only. Legacy KB+M key, combo, or mouse button to quick-start or replay a scene near Mandy or an escort (saved in intimacy-keys.ini); off by default. Gamepads do not support debug binds.",
        values: || keybinds::choice_values(keybinds::Action::QuickStart),
        get: || keybinds::choice_get(keybinds::Action::QuickStart),
        set: |i| keybinds::choice_set(keybinds::Action::QuickStart, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_open_modal",
        label: "Debug: KB+M: Choice Dialog",
        help: "Debug only. Legacy KB+M key or combo to open the native Choice Dialog (saved in intimacy-keys.ini); off by default. Gamepads do not support debug binds.",
        values: || keybinds::choice_values(keybinds::Action::OpenModal),
        get: || keybinds::choice_get(keybinds::Action::OpenModal),
        set: |i| keybinds::choice_set(keybinds::Action::OpenModal, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_speed_up",
        label: "KB+M: Speed Up",
        help: "KB+M key, combo, or scroll wheel to increase scene playback speed.",
        values: || keybinds::choice_values(keybinds::Action::SpeedUp),
        get: || keybinds::choice_get(keybinds::Action::SpeedUp),
        set: |i| keybinds::choice_set(keybinds::Action::SpeedUp, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_speed_down",
        label: "KB+M: Speed Down",
        help: "KB+M key, combo, or scroll wheel to decrease scene playback speed.",
        values: || keybinds::choice_values(keybinds::Action::SpeedDown),
        get: || keybinds::choice_get(keybinds::Action::SpeedDown),
        set: |i| keybinds::choice_set(keybinds::Action::SpeedDown, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_cycle_camera",
        label: "KB+M: Cycle Camera",
        help: "KB+M key, combo, or mouse button to cycle Orbit / POV / Close-Up camera angles.",
        values: || keybinds::choice_values(keybinds::Action::CycleCamera),
        get: || keybinds::choice_get(keybinds::Action::CycleCamera),
        set: |i| keybinds::choice_set(keybinds::Action::CycleCamera, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_cycle_outfit",
        label: "KB+M: Cycle Outfit",
        help: "KB+M key, combo, or mouse button to cycle Bikini / Top Off / Full Nude / Original Outfits.",
        values: || keybinds::choice_values(keybinds::Action::CycleOutfit),
        get: || keybinds::choice_get(keybinds::Action::CycleOutfit),
        set: |i| keybinds::choice_set(keybinds::Action::CycleOutfit, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_move_mod",
        label: "KB+M: Move Scene (Hold)",
        help: "Optional KB+M modifier (Alt, Ctrl, Shift, RMB, Mouse4/5) held with WASD / E / Q + mouse drag to move, lift, and rotate the whole scene.",
        values: || keybinds::choice_values(keybinds::Action::MoveMod),
        get: || keybinds::choice_get(keybinds::Action::MoveMod),
        set: |i| keybinds::choice_set(keybinds::Action::MoveMod, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_nudge_reset",
        label: "KB+M: Reset Position",
        help: "KB+M key, combo, or mouse button to reset scene & actor alignment offsets.",
        values: || keybinds::choice_values(keybinds::Action::NudgeReset),
        get: || keybinds::choice_get(keybinds::Action::NudgeReset),
        set: |i| keybinds::choice_set(keybinds::Action::NudgeReset, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_erect_up",
        label: "KB+M: Erection Up",
        help: "KB+M key or combo to angle male genital pose upward during active scenes.",
        values: || keybinds::choice_values(keybinds::Action::ErectUp),
        get: || keybinds::choice_get(keybinds::Action::ErectUp),
        set: |i| keybinds::choice_set(keybinds::Action::ErectUp, i),
    });
    register_choice(Choice {
        group: "Intimacy",
        key: "intimacy.key_erect_down",
        label: "KB+M: Erection Down",
        help: "KB+M key or combo to angle male genital pose downward during active scenes.",
        values: || keybinds::choice_values(keybinds::Action::ErectDown),
        get: || keybinds::choice_get(keybinds::Action::ErectDown),
        set: |i| keybinds::choice_set(keybinds::Action::ErectDown, i),
    });
}
