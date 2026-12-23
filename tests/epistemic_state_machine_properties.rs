use std::collections::HashMap;

use syntra_lang::{
    EpistemicBinding, EpistemicEnvironment, EpistemicState, EpistemicTransitionContract,
    EpistemicTransitionError, Span,
};

const NAMES: [&str; 5] = ["signal", "belief", "forecast", "observation", "claim"];
const STATES: [EpistemicState; 6] = [
    EpistemicState::Observed,
    EpistemicState::Inferred,
    EpistemicState::Assumed,
    EpistemicState::Uncertain,
    EpistemicState::Resolved,
    EpistemicState::Known,
];

#[derive(Clone, Copy)]
struct DeterministicRng(u64);

impl DeterministicRng {
    fn next(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.0 = value;
        value.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn index(&mut self, upper_exclusive: usize) -> usize {
        (self.next() as usize) % upper_exclusive
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ModelBinding {
    state: EpistemicState,
    contract: Option<EpistemicTransitionContract>,
}

#[derive(Debug, Clone)]
struct EpistemicModel {
    scopes: Vec<HashMap<&'static str, ModelBinding>>,
}

impl EpistemicModel {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn exit_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    fn lookup(&self, name: &'static str) -> Option<&ModelBinding> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn declare(&mut self, name: &'static str, state: EpistemicState) -> bool {
        let current = self.scopes.last_mut().expect("root scope is permanent");
        if current.contains_key(name) {
            return false;
        }
        current.insert(
            name,
            ModelBinding {
                state,
                contract: None,
            },
        );
        true
    }

    fn set_contract(
        &mut self,
        name: &'static str,
        contract: EpistemicTransitionContract,
    ) -> Result<(), EpistemicTransitionError> {
        let current_index = self.scopes.len() - 1;
        if !self.scopes[current_index].contains_key(name) {
            let inherited = self
                .scopes
                .iter()
                .rev()
                .skip(1)
                .find_map(|scope| scope.get(name))
                .cloned();
            match inherited {
                Some(binding) => {
                    self.scopes[current_index].insert(name, binding);
                }
                None => return Err(EpistemicTransitionError::BindingNotFound),
            }
        }
        self.scopes[current_index]
            .get_mut(name)
            .expect("binding exists in current model scope")
            .contract = Some(contract);
        Ok(())
    }

    fn transition(
        &mut self,
        name: &'static str,
        target: EpistemicState,
    ) -> Result<(), EpistemicTransitionError> {
        let current_index = self.scopes.len() - 1;
        if !self.scopes[current_index].contains_key(name) {
            return if self.lookup(name).is_some() {
                Err(EpistemicTransitionError::ScopeMutationRequiresLocalBinding)
            } else {
                Err(EpistemicTransitionError::BindingNotFound)
            };
        }

        let binding = self.scopes[current_index]
            .get_mut(name)
            .expect("binding exists in current model scope");
        let contract = binding
            .contract
            .as_ref()
            .ok_or(EpistemicTransitionError::ContractNotDefined)?;
        if !contract.allowed_from.contains(&binding.state) {
            return Err(EpistemicTransitionError::SourceStateNotAllowed);
        }
        if !contract.allowed_to.contains(&target) {
            return Err(EpistemicTransitionError::TargetStateNotAllowed);
        }
        binding.state = target;
        Ok(())
    }
}

fn make_binding(name: &'static str, state: EpistemicState) -> EpistemicBinding<'static> {
    EpistemicBinding::new(name, "Signal", state, Span::new(0, 6))
}

fn generated_contract(rng: &mut DeterministicRng) -> EpistemicTransitionContract {
    let from_mask = rng.next() as u8;
    let to_mask = rng.next() as u8;
    let mut allowed_from = Vec::new();
    let mut allowed_to = Vec::new();

    for (index, state) in STATES.into_iter().enumerate() {
        if from_mask & (1 << index) != 0 {
            allowed_from.push(state);
            if rng.next() & 3 == 0 {
                allowed_from.push(state);
            }
        }
        if to_mask & (1 << index) != 0 {
            allowed_to.push(state);
            if rng.next() & 3 == 0 {
                allowed_to.push(state);
            }
        }
    }

    EpistemicTransitionContract::new(allowed_from, allowed_to)
}

fn assert_matches_model(
    environment: &EpistemicEnvironment<'static>,
    model: &EpistemicModel,
    seed: u64,
    step: usize,
) {
    for name in NAMES {
        let expected = model.lookup(name);
        let actual = environment.lookup(name);
        match (expected, actual) {
            (None, None) => {}
            (Some(expected), Some(actual)) => {
                assert_eq!(actual.name, name, "seed={seed:#x} step={step} name={name}");
                assert_eq!(
                    actual.epistemic_state, expected.state,
                    "binding state drift: seed={seed:#x} step={step} name={name}"
                );
                assert_eq!(
                    actual.ty.state, expected.state,
                    "type-state drift: seed={seed:#x} step={step} name={name}"
                );
                assert_eq!(actual.ty.type_name, "Signal");
                assert_eq!(
                    actual.contract.transition, expected.contract,
                    "contract overlay drift: seed={seed:#x} step={step} name={name}"
                );
                assert_eq!(actual.span, Span::new(0, 6));
            }
            (expected, actual) => panic!(
                "lookup mismatch: seed={seed:#x} step={step} name={name} expected={expected:?} actual={actual:?}"
            ),
        }
    }
}

#[test]
fn generated_scope_and_transition_traces_match_independent_reference_model() {
    const SEEDS: [u64; 8] = [
        1,
        7,
        42,
        0x5EED,
        0xC0FFEE,
        0xDEADBEEF,
        0x1234_5678,
        0xA5A5_A5A5,
    ];
    const STEPS_PER_SEED: usize = 1_000;
    const MAX_SCOPE_DEPTH: usize = 12;

    let mut successful_transitions = 0usize;
    let mut rejected_transitions = 0usize;
    let mut contract_overlays = 0usize;
    let mut rejected_declarations = 0usize;

    for seed in SEEDS {
        let mut rng = DeterministicRng(seed);
        let mut environment = EpistemicEnvironment::new();
        let mut model = EpistemicModel::new();

        // Seed each trace with visible root bindings so generated operations
        // can exercise inherited mutation rejection and local overlays.
        for (index, name) in NAMES.into_iter().enumerate() {
            let state = STATES[index % STATES.len()];
            assert!(model.declare(name, state));
            environment
                .declare(name, make_binding(name, state))
                .expect("unique root setup declaration succeeds");
        }
        assert_matches_model(&environment, &model, seed, 0);

        for step in 0..STEPS_PER_SEED {
            let name = NAMES[rng.index(NAMES.len())];
            match rng.next() % 6 {
                0 if model.scopes.len() < MAX_SCOPE_DEPTH => {
                    model.enter_scope();
                    environment.enter_scope();
                }
                0 => {
                    model.exit_scope();
                    environment.exit_scope();
                }
                1 => {
                    model.exit_scope();
                    environment.exit_scope();
                }
                2 => {
                    let state = STATES[rng.index(STATES.len())];
                    let expected = model.declare(name, state);
                    let actual = environment.declare(name, make_binding(name, state)).is_ok();
                    assert_eq!(actual, expected, "declare: seed={seed:#x} step={step}");
                    if !expected {
                        rejected_declarations += 1;
                    }
                }
                3 => {
                    let contract = generated_contract(&mut rng);
                    let expected = model.set_contract(name, contract.clone());
                    let actual = environment.set_transition_contract(name, contract);
                    assert_eq!(actual, expected, "contract: seed={seed:#x} step={step}");
                    if actual.is_ok() {
                        contract_overlays += 1;
                    }
                }
                _ => {
                    let target = STATES[rng.index(STATES.len())];
                    let expected = model.transition(name, target);
                    let actual = environment.transition_state(name, target);
                    assert_eq!(actual, expected, "transition: seed={seed:#x} step={step}");
                    if actual.is_ok() {
                        successful_transitions += 1;
                    } else {
                        rejected_transitions += 1;
                    }
                }
            }
            assert_matches_model(&environment, &model, seed, step + 1);
        }

        // Exit every remaining nested scope and compare after each unwind.
        while model.scopes.len() > 1 {
            model.exit_scope();
            environment.exit_scope();
            assert_matches_model(&environment, &model, seed, STEPS_PER_SEED);
        }
    }

    assert!(successful_transitions > 100);
    assert!(rejected_transitions > 100);
    assert!(contract_overlays > 100);
    assert!(rejected_declarations > 0);
}
