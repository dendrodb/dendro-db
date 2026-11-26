//! Minimal pass framework for the SSA module.
//!
//! This is intentionally not a general MLIR-style pass manager: passes run in
//! insertion order on the whole module, and the verifier runs after **every**
//! pass.  A failing pass (or a failed verification) stops the manager and is
//! returned to the caller; there is no rollback and no silent continue, so a
//! partially rewritten module is never mistaken for a valid pipeline result.
//!
//! Design: `docs/DESIGN-ir-v2-ssa.md` §2/§8 and `docs/PLAN-ir-v2-p1b-p4.md` P2.

use std::fmt;

use crate::model::Module;
use crate::verify::{verify, VerifyError};

/// One module-level rewrite.  `run` may leave the module partially modified on
/// error; the caller (usually [`PassManager`]) must treat that error as fatal.
pub trait Pass {
    /// Stable diagnostic name, e.g. `"std.filter-order"`.
    fn name(&self) -> &str;

    /// Rewrite `module` in place.  Return an explicit message on failure.
    fn run(&mut self, module: &mut Module) -> Result<(), String>;
}

/// Why a pass pipeline stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassManagerError {
    /// `Pass::run` itself returned an error.
    Pass { pass: String, message: String },
    /// The pass returned `Ok`, but the resulting module did not verify.
    Verify {
        pass: String,
        errors: Vec<VerifyError>,
    },
}

impl fmt::Display for PassManagerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PassManagerError::Pass { pass, message } => {
                write!(f, "pass `{pass}` failed: {message}")
            }
            PassManagerError::Verify { pass, errors } => {
                let messages = errors
                    .iter()
                    .map(|error| error.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                write!(f, "pass `{pass}` produced an invalid module: {messages}")
            }
        }
    }
}

impl std::error::Error for PassManagerError {}

/// Sequential pass pipeline with per-pass verification.
#[derive(Default)]
pub struct PassManager {
    passes: Vec<Box<dyn Pass>>,
}

impl PassManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a pass; passes execute in insertion order.
    pub fn add<P: Pass + 'static>(&mut self, pass: P) -> &mut Self {
        self.passes.push(Box::new(pass));
        self
    }

    pub fn len(&self) -> usize {
        self.passes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.passes.is_empty()
    }

    /// Run every pass in order.  After each pass the whole module is verified;
    /// the first pass error or verification failure is returned and no later
    /// pass runs.
    pub fn run(&mut self, module: &mut Module) -> Result<(), PassManagerError> {
        for pass in &mut self.passes {
            let name = pass.name().to_string();
            pass.run(module).map_err(|message| PassManagerError::Pass {
                pass: name.clone(),
                message,
            })?;
            verify(module).map_err(|errors| PassManagerError::Verify { pass: name, errors })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    use crate::model::{Module, Type};

    use super::{Pass, PassManager, PassManagerError};

    fn sample_module() -> Module {
        let mut module = Module::new();
        let plan = Type::Other("plan".to_string());
        let (_func, entry) = module.add_function("q", Vec::new(), plan.clone());
        let (_values, results) = module.add_op(
            entry,
            "std.values",
            Vec::new(),
            vec![plan],
            BTreeMap::new(),
            Vec::new(),
        );
        module.add_op(
            entry,
            "std.return",
            vec![results[0]],
            Vec::new(),
            BTreeMap::new(),
            Vec::new(),
        );
        module
    }

    struct RecordPass {
        label: &'static str,
        log: Rc<RefCell<Vec<&'static str>>>,
        add_bad_op: bool,
    }

    impl Pass for RecordPass {
        fn name(&self) -> &str {
            self.label
        }

        fn run(&mut self, module: &mut Module) -> Result<(), String> {
            self.log.borrow_mut().push(self.label);
            if self.add_bad_op {
                let entry = module.entry_block(crate::model::FuncId(0));
                // Appending after the terminator makes the module invalid; the
                // pass still returns Ok, so only the manager's verify catches it.
                module.add_op(
                    entry,
                    "std.values",
                    Vec::new(),
                    vec![Type::Other("plan".to_string())],
                    BTreeMap::new(),
                    Vec::new(),
                );
            }
            Ok(())
        }
    }

    #[test]
    fn runs_passes_in_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut manager = PassManager::new();
        manager.add(RecordPass {
            label: "first",
            log: Rc::clone(&log),
            add_bad_op: false,
        });
        manager.add(RecordPass {
            label: "second",
            log: Rc::clone(&log),
            add_bad_op: false,
        });

        let mut module = sample_module();
        manager.run(&mut module).expect("pipeline must verify");
        assert_eq!(&*log.borrow(), &["first", "second"]);
        assert_eq!(manager.len(), 2);
        assert!(!manager.is_empty());
    }

    #[test]
    fn verifier_failure_stops_the_pipeline() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut manager = PassManager::new();
        manager.add(RecordPass {
            label: "invalidating",
            log: Rc::clone(&log),
            add_bad_op: true,
        });
        manager.add(RecordPass {
            label: "must-not-run",
            log: Rc::clone(&log),
            add_bad_op: false,
        });

        let mut module = sample_module();
        let error = manager
            .run(&mut module)
            .expect_err("invalid module must stop the pipeline");
        match error {
            PassManagerError::Verify { pass, errors } => {
                assert_eq!(pass, "invalidating");
                assert!(!errors.is_empty());
            }
            other => panic!("expected a verifier failure, got {other:?}"),
        }
        assert_eq!(&*log.borrow(), &["invalidating"]);
    }

    #[test]
    fn pass_error_stops_the_pipeline() {
        struct Fail;
        impl Pass for Fail {
            fn name(&self) -> &str {
                "fail"
            }
            fn run(&mut self, _module: &mut Module) -> Result<(), String> {
                Err("boom".to_string())
            }
        }

        let mut manager = PassManager::new();
        manager.add(Fail);
        manager.add(RecordPass {
            label: "must-not-run",
            log: Rc::new(RefCell::new(Vec::new())),
            add_bad_op: false,
        });
        let mut module = sample_module();
        let error = manager
            .run(&mut module)
            .expect_err("pass error must stop the pipeline");
        assert_eq!(
            error,
            PassManagerError::Pass {
                pass: "fail".to_string(),
                message: "boom".to_string(),
            }
        );
    }
}
