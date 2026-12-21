//! Device-independent action snapshot for VISF's active-scene controls.
//!
//! Physical keyboard, mouse and controller polling belongs at the frame-input boundary. Scene
//! gameplay logic consumes only semantic actions from this snapshot.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum SceneAction {
    EndScene,
    NextStage,
    PrevStage,
    NextPack,
    PrevPack,
    SpeedUp,
    SpeedDown,
    CycleCamera,
    CycleOutfit,
    ErectDown,
    ErectUp,
    NudgeTarget,
    NudgeLeft,
    NudgeRight,
    NudgeForward,
    NudgeBack,
    NudgeDown,
    NudgeUp,
    NudgeRotLeft,
    NudgeRotRight,
    NudgeReset,
    ResetPos,
}

impl SceneAction {
    const COUNT: usize = Self::ResetPos as usize + 1;
}

#[derive(Clone, Debug)]
pub(crate) struct SceneActionMap {
    pressed: [bool; SceneAction::COUNT],
    wheel_consumed: bool,
}

impl SceneActionMap {
    pub(crate) const fn none() -> Self {
        Self {
            pressed: [false; SceneAction::COUNT],
            wheel_consumed: false,
        }
    }

    pub(crate) fn set(&mut self, action: SceneAction, pressed: bool) {
        self.pressed[action as usize] = pressed;
    }

    pub(crate) fn mark_wheel_consumed(&mut self) {
        self.wheel_consumed = true;
    }

    pub(crate) fn pressed(&self, action: SceneAction) -> bool {
        self.pressed[action as usize]
    }

    pub(crate) fn wheel_consumed(&self) -> bool {
        self.wheel_consumed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_action_map_is_semantic_and_exclusive() {
        let mut map = SceneActionMap::none();
        assert!(!map.pressed(SceneAction::NextStage));
        map.set(SceneAction::NextStage, true);
        assert!(map.pressed(SceneAction::NextStage));
        assert!(!map.pressed(SceneAction::PrevStage));
        map.mark_wheel_consumed();
        assert!(map.wheel_consumed());
    }
}
