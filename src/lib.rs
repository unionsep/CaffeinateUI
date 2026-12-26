/// Whether keeping the Mac awake is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaffeinateState {
    On,
    Off,
}

impl CaffeinateState {
    pub fn is_on(self) -> bool {
        self == Self::On
    }

    /// Toggle the state and return whether it is now enabled.
    pub fn toggle(&mut self) -> bool {
        *self = match self {
            Self::On => Self::Off,
            Self::Off => Self::On,
        };
        self.is_on()
    }
}

#[cfg(test)]
mod tests {
    use super::CaffeinateState;

    #[test]
    fn toggling_on_disables_and_enables_again() {
        let mut state = CaffeinateState::On;

        assert!(!state.toggle());
        assert_eq!(state, CaffeinateState::Off);
        assert!(state.toggle());
        assert_eq!(state, CaffeinateState::On);
    }

    #[test]
    fn toggling_off_enables() {
        let mut state = CaffeinateState::Off;

        assert!(state.toggle());
        assert!(state.is_on());
    }
}
