// arifFlow governance/mod.rs — Flow-level governance
//
// Checkpoint management, VAULT999 sealing, Kabarkan tracing hooks.
// Every governance component operates under A3 (Checkpoint-with-Verdict)
// and A5 (Metabolic-Closure).

pub mod checkpoint;
pub mod cooling;
pub mod entity_class;
pub mod invariants;
pub mod kabarkan;
pub mod kabarkan_fq;
pub mod lineage;
pub mod tri_witness;
pub mod vault999;

pub use checkpoint::{CheckpointError, CheckpointManager, CheckpointState};
pub use cooling::{Convergence, CoolingEntry, CoolingLedger, CoolingSummary, DriftSeverity};
pub use entity_class::{ActorClass, ClassDeclaration, ClassRegistry, DeclarationSource};
pub use invariants::{
    ActorFlowState, EnforcerAction, FlowInvariant, FqThresholds, HoldRecord, InvariantCheck,
    InvariantEnforcer, InvariantReport, InvariantStatus, federation_fq_aggregate,
    federation_unmeasured_executing_actors, now_ns,
};
pub use kabarkan::KabarkanTracer;
pub use kabarkan_fq::{
    FqAlertEvent, FqAlertSeverity, FqCoolingCorrelationEvent, FqLaneEvent, FqSnapshotEvent,
    FqTrend, KabarkanFqInstrument,
};
pub use lineage::{
    ClassificationBlock, EdgeFailure, GenesisAnchor, InMemoryReceiptStore, JsonlReceiptStore,
    LineageEdge, LineageNode, LineageNodeKind, LineageProof, LineageResolver, LineageStatus,
    ReceiptCycle, ReceiptStore, ReceiptStoreError, SealBindingStatus,
};
pub use tri_witness::{
    AgentCandidate, ConsensusResolution, TriWitness, TriWitnessVerdict, WitnessChannel,
    WitnessMergeResult, resolve_consensus_with_tiebreaker,
};
pub use vault999::{SealReceipt, Vault999Sealer};
