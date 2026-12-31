//! Backend-independent control-flow MIR and structural verifier.
use hertz_diagnostics::Diagnostic;
use hertz_semantic::{BinaryOperator, Comparison, UnaryOperator};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

mod lower;
pub use lower::lower_module;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BlockId(pub u32);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Module {
    pub functions: Vec<Function>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Type>,
    pub returns: Type,
    pub locals: Vec<Local>,
    /// Function-local loan metadata referenced by `BorrowLocal` instructions.
    pub borrows: Vec<BorrowRecord>,
    /// Bindings whose current values carry reference identities.
    pub reference_bindings: Vec<ReferenceBinding>,
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocalId(pub u32);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Local {
    pub id: LocalId,
    pub name: String,
    pub ty: Type,
    pub parameter_index: Option<u32>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiteralValue {
    None,
    Bool(bool),
    Int(i64),
    Float(u64),
    Str(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}
/// Ownership intent for reading a local into an SSA value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalAccess {
    Copy,
    Move,
    SharedBorrow,
}

/// Stable identity for a MIR borrow. IDs are function-local and deterministic.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BorrowId(pub u32);

/// Borrow capability represented by a loan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BorrowKind {
    Shared,
    Mutable,
}

/// A place in the current MIR. The initial MIR supports whole-local places;
/// projections are deliberately represented now so field-sensitive analysis
/// can be added without replacing the loan identity model.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Place {
    pub local: LocalId,
    pub projections: Vec<Projection>,
}

impl Place {
    #[must_use]
    pub const fn local(local: LocalId) -> Self {
        Self {
            local,
            projections: Vec::new(),
        }
    }

    /// Conservative overlap: distinct locals are disjoint; whole-local places
    /// overlap every projection of that local. Until field metadata is present,
    /// unknown/dynamic projections are treated as overlapping.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.local != other.local {
            return false;
        }
        for (left, right) in self.projections.iter().zip(&other.projections) {
            if left == right {
                continue;
            }
            match (left, right) {
                (Projection::Field(a), Projection::Field(b)) if a != b => return false,
                (Projection::ConstantIndex(a), Projection::ConstantIndex(b)) if a != b => {
                    return false;
                }
                _ => return true,
            }
        }
        true
    }
}

/// Stable identity for a place-sensitive move path.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MovePathId(pub u32);

/// Definite-initialization state for one move path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InitState {
    Uninitialized,
    Initialized,
    Moved,
    MaybeInitialized,
}

/// One node in the place-sensitive move-path tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MovePath {
    pub id: MovePathId,
    pub place: Place,
    pub parent: Option<MovePathId>,
    pub children: Vec<MovePathId>,
}

/// Deterministic move-path tree derived from locals and places present in MIR.
/// This first increment builds path structure; field-sensitive transfer
/// functions and drop flags are implemented in later ownership passes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MovePathTree {
    pub paths: Vec<MovePath>,
    by_place: BTreeMap<Place, MovePathId>,
}

impl MovePathTree {
    #[must_use]
    pub fn for_function(function: &Function) -> Self {
        let mut places = BTreeSet::new();
        for local in &function.locals {
            places.insert(Place::local(local.id));
        }
        for record in &function.borrows {
            add_place_prefixes(&mut places, &record.place);
        }
        for block in &function.blocks {
            for instruction in &block.instructions {
                match instruction {
                    Instruction::MutatePlace { place }
                    | Instruction::ReadPlace { place, .. }
                    | Instruction::MovePlace { place }
                    | Instruction::StorePlace { place, .. } => {
                        add_place_prefixes(&mut places, place)
                    }
                    _ => {}
                }
            }
        }

        let mut tree = Self::default();
        for place in places {
            let id =
                MovePathId(u32::try_from(tree.paths.len()).expect("MIR move-path count fits u32"));
            let parent = if place.projections.is_empty() {
                None
            } else {
                let mut parent_place = place.clone();
                parent_place.projections.pop();
                tree.by_place.get(&parent_place).copied()
            };
            tree.by_place.insert(place.clone(), id);
            tree.paths.push(MovePath {
                id,
                place,
                parent,
                children: Vec::new(),
            });
            if let Some(parent_id) = parent {
                tree.paths[parent_id.0 as usize].children.push(id);
            }
        }
        tree
    }

    #[must_use]
    pub fn id_for(&self, place: &Place) -> Option<MovePathId> {
        self.by_place.get(place).copied()
    }
}

fn add_place_prefixes(places: &mut BTreeSet<Place>, place: &Place) {
    places.insert(Place::local(place.local));
    for length in 1..=place.projections.len() {
        places.insert(Place {
            local: place.local,
            projections: place.projections[..length].to_vec(),
        });
    }
}

/// Statically known projections supported by the ownership model.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Projection {
    Field(u32),
    ConstantIndex(u64),
    DynamicIndex,
    Dereference,
}

/// Explicit borrow lifetime in MIR control-flow coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BorrowRegion {
    pub start: BlockId,
    pub end: BlockId,
}

/// A loan records the unique origin and capability of a borrowed place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BorrowRecord {
    pub id: BorrowId,
    pub place: Place,
    pub kind: BorrowKind,
    pub region: BorrowRegion,
    pub parent: Option<BorrowId>,
}

/// Static mapping from a local reference binding to its underlying loan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReferenceBinding {
    pub local: LocalId,
    pub borrow: BorrowId,
    pub kind: BorrowKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Instruction {
    Constant {
        result: u32,
        ty: Type,
    },
    Literal {
        result: u32,
        value: LiteralValue,
        ty: Type,
    },
    LoadLocal {
        result: u32,
        local: LocalId,
        ty: Type,
        access: LocalAccess,
    },
    /// Read a reference binding while preserving its exact loan provenance.
    ReferenceRead {
        result: u32,
        local: LocalId,
        borrow: BorrowId,
        kind: BorrowKind,
        ty: Type,
    },
    StoreLocal {
        local: LocalId,
        value: u32,
    },
    /// Read a referent through a provenance-checked reference binding.
    DereferenceReference {
        result: u32,
        local: LocalId,
        borrow: BorrowId,
        kind: BorrowKind,
        ty: Type,
    },
    /// Create a loan. The resulting reference is represented as a MIR value
    /// carrying a `BorrowRecord` in the function's loan table.
    BorrowLocal {
        result: u32,
        borrow: BorrowId,
        place: Place,
        kind: BorrowKind,
        region: BorrowRegion,
        parent: Option<BorrowId>,
    },
    /// Bind a new source-level reference to an owner place. This instruction
    /// is the semantic loan-creation operation consumed by loan dataflow.
    CreateReference {
        result: u32,
        destination: LocalId,
        borrow: BorrowId,
        place: Place,
        kind: BorrowKind,
        region: BorrowRegion,
        parent: Option<BorrowId>,
    },
    /// End a loan explicitly. NLL elaboration may insert this instruction
    /// after its liveness analysis proves the reference is no longer used.
    EndBorrow {
        borrow: BorrowId,
    },
    /// Remove one reference binding without ending the underlying loan.
    /// NLL ends the loan only when no remaining binding/use is live.
    UnbindReference {
        local: LocalId,
        borrow: BorrowId,
    },
    /// Copy a shared reference binding while preserving its loan identity.
    CopyReference {
        source: LocalId,
        destination: LocalId,
        borrow: BorrowId,
    },
    /// Move a mutable reference binding and invalidate its source.
    MoveReference {
        source: LocalId,
        destination: LocalId,
        borrow: BorrowId,
    },
    /// Mutate a place through ordinary owner access. Access through a mutable
    /// loan is a separate future MIR operation.
    MutatePlace {
        place: Place,
    },
    ReadPlace {
        result: u32,
        place: Place,
        ty: Type,
    },
    MovePlace {
        place: Place,
    },
    StorePlace {
        place: Place,
        value: u32,
    },
    /// Deterministically destroy an initialized owned local. Drop elaboration
    /// inserts this only on paths where initialization is proven.
    DropLocal {
        local: LocalId,
    },
    /// Destroy an initialized projected subobject.
    DropPlace {
        place: Place,
    },
    /// Keep an imported or local loan live across a call boundary.
    BorrowUse {
        borrow: BorrowId,
    },
    Binary {
        result: u32,
        op: BinaryOperator,
        ty: Type,
        left: u32,
        right: u32,
    },
    Unary {
        result: u32,
        op: UnaryOperator,
        ty: Type,
        value: u32,
    },
    Compare {
        result: u32,
        op: Comparison,
        left: u32,
        right: u32,
    },
    Call {
        result: Option<u32>,
        function: String,
        arguments: Vec<u32>,
        returns: Type,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Terminator {
    Return(Option<u32>),
    Jump(BlockId),
    Branch {
        condition: u32,
        then_block: BlockId,
        else_block: BlockId,
    },
    Unreachable,
}

/// Check function, local, value, type and control-flow references in a MIR module.
///
/// # Errors
/// Returns one or more verifier diagnostics when the module violates MIR invariants.
pub fn verify_module(module: &Module) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let functions: BTreeMap<_, _> = module
        .functions
        .iter()
        .map(|function| (function.name.as_str(), function))
        .collect();
    if functions.len() != module.functions.len() {
        errors.push(Diagnostic::error(
            "HRT3001",
            "duplicate function name in MIR module",
        ));
    }
    for function in &module.functions {
        verify_function(function, &functions, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[allow(clippy::too_many_lines)]
fn verify_function(
    function: &Function,
    functions: &BTreeMap<&str, &Function>,
    errors: &mut Vec<Diagnostic>,
) {
    if matches!(function.returns, Type::Borrow(_) | Type::MutableBorrow(_)) {
        errors.push(Diagnostic::error("HRT3062", format!("function '{}': borrowed return types require an explicit lifetime contract, which is not implemented", function.name)));
    }
    let mut locals = BTreeMap::new();
    let mut parameter_indices = BTreeSet::new();
    for local in &function.locals {
        if locals.insert(local.id, local).is_some() {
            errors.push(Diagnostic::error(
                "HRT3011",
                format!(
                    "function '{}': duplicate local id {}",
                    function.name, local.id.0
                ),
            ));
        }
        if let Some(index) = local.parameter_index
            && (usize::try_from(index).map_or(true, |index| index >= function.parameters.len())
                || function.parameters.get(index as usize) != Some(&local.ty)
                || !parameter_indices.insert(index))
        {
            errors.push(Diagnostic::error(
                "HRT3012",
                format!(
                    "function '{}': invalid parameter local {}",
                    function.name, local.name
                ),
            ));
        }
    }
    if parameter_indices.len() != function.parameters.len() {
        errors.push(Diagnostic::error(
            "HRT3013",
            format!(
                "function '{}': parameter locals do not match function signature",
                function.name
            ),
        ));
    }

    let mut reference_binding_keys = BTreeSet::new();
    for binding in &function.reference_bindings {
        let local_type = locals.get(&binding.local).map(|local| &local.ty);
        let (expected_kind, referent_type) = match (binding.kind, local_type) {
            (BorrowKind::Shared, Some(Type::Borrow(inner))) => {
                (Some(BorrowKind::Shared), Some(inner.as_ref()))
            }
            (BorrowKind::Mutable, Some(Type::MutableBorrow(inner))) => {
                (Some(BorrowKind::Mutable), Some(inner.as_ref()))
            }
            _ => (None, None),
        };
        let loan = function
            .borrows
            .iter()
            .find(|loan| loan.id == binding.borrow);
        let place_type = loan
            .and_then(|loan| locals.get(&loan.place.local).map(|local| (loan, local)))
            .map(|(loan, local)| {
                if loan
                    .place
                    .projections
                    .iter()
                    .any(|projection| *projection == Projection::Dereference)
                {
                    match &local.ty {
                        Type::Borrow(inner) | Type::MutableBorrow(inner) => inner.as_ref(),
                        other => other,
                    }
                } else {
                    &local.ty
                }
            });
        if expected_kind != Some(binding.kind)
            || loan.map_or(true, |loan| loan.kind != binding.kind)
            || referent_type != place_type
            || !reference_binding_keys.insert((binding.local, binding.borrow))
        {
            errors.push(Diagnostic::error(
                "HRT3042",
                format!("function '{}': reference binding for local {} has an invalid type, loan identity or duplicate mapping", function.name, binding.local.0),
            ));
        }
    }

    let mut blocks = BTreeMap::new();
    for block in &function.blocks {
        if blocks.insert(block.id, block).is_some() {
            errors.push(Diagnostic::error(
                "HRT3002",
                format!(
                    "function '{}': duplicate block id {}",
                    function.name, block.id.0
                ),
            ));
        }
    }
    if !blocks.contains_key(&function.entry) {
        errors.push(Diagnostic::error(
            "HRT3003",
            format!(
                "function '{}': entry block {} does not exist",
                function.name, function.entry.0
            ),
        ));
    }

    // MIR values are function-unique identifiers, even though this MIR
    // contract intentionally keeps value uses within their defining block.
    let mut function_value_ids = BTreeSet::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            let result = match instruction {
                Instruction::Constant { result, .. }
                | Instruction::Literal { result, .. }
                | Instruction::LoadLocal { result, .. }
                | Instruction::ReferenceRead { result, .. }
                | Instruction::DereferenceReference { result, .. }
                | Instruction::ReadPlace { result, .. }
                | Instruction::Binary { result, .. }
                | Instruction::Unary { result, .. }
                | Instruction::Compare { result, .. }
                | Instruction::BorrowLocal { result, .. }
                | Instruction::CreateReference { result, .. } => Some(*result),
                Instruction::Call { result, .. } => *result,
                Instruction::StoreLocal { .. }
                | Instruction::UnbindReference { .. }
                | Instruction::EndBorrow { .. }
                | Instruction::CopyReference { .. }
                | Instruction::MoveReference { .. }
                | Instruction::MutatePlace { .. }
                | Instruction::MovePlace { .. }
                | Instruction::StorePlace { .. }
                | Instruction::DropLocal { .. }
                | Instruction::DropPlace { .. }
                | Instruction::BorrowUse { .. } => None,
            };
            if let Some(result) = result
                && !function_value_ids.insert(result)
            {
                errors.push(Diagnostic::error(
                    "HRT3024",
                    format!(
                        "function '{}': SSA value %{} is defined more than once across the function",
                        function.name, result
                    ),
                ));
            }
        }
    }

    // Every block in a function must be reachable from its declared entry.
    // Cross-block data is transported through typed local slots; SSA values
    // are deliberately block-local, so no phi/dominance relation is needed.
    if blocks.contains_key(&function.entry) {
        let mut reachable = BTreeSet::new();
        let mut pending = vec![function.entry];
        while let Some(block_id) = pending.pop() {
            if !reachable.insert(block_id) {
                continue;
            }
            let Some(block) = blocks.get(&block_id) else {
                continue;
            };
            match block.terminator {
                Terminator::Jump(target) => pending.push(target),
                Terminator::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    pending.push(then_block);
                    pending.push(else_block);
                }
                Terminator::Return(_) | Terminator::Unreachable => {}
            }
        }
        for block in &function.blocks {
            if !reachable.contains(&block.id) {
                errors.push(Diagnostic::error(
                    "HRT3025",
                    format!(
                        "function '{}': block {} is unreachable from entry block {}",
                        function.name, block.id.0, function.entry.0
                    ),
                ));
            }
        }
    }

    for block in &function.blocks {
        let mut values = BTreeMap::<u32, Type>::new();
        for instruction in &block.instructions {
            match instruction {
                Instruction::Constant { result, ty } => {
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Literal { result, value, ty } => {
                    let expected = match value {
                        LiteralValue::None => Type::None,
                        LiteralValue::Bool(_) => Type::Bool,
                        LiteralValue::Int(_) => Type::Int,
                        LiteralValue::Float(_) => Type::Float,
                        LiteralValue::Str(_) => Type::Str,
                    };
                    if *ty != expected {
                        errors.push(Diagnostic::error(
                            "HRT3014",
                            format!(
                                "function '{}', block {}: literal type mismatch",
                                function.name, block.id.0
                            ),
                        ));
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::LoadLocal {
                    result,
                    local,
                    ty,
                    access,
                } => {
                    match locals.get(local) {
                        Some(declaration) if declaration.ty == *ty => {
                            let valid_access = match access {
                                LocalAccess::Copy => ty.is_copy(),
                                LocalAccess::Move | LocalAccess::SharedBorrow => !ty.is_copy(),
                            };
                            if matches!(ty, Type::Borrow(_) | Type::MutableBorrow(_)) {
                                errors.push(Diagnostic::error(
                                    "HRT3054",
                                    format!("function '{}', block {}: reference local '{}' must be read with provenance-carrying ReferenceRead, not LoadLocal", function.name, block.id.0, declaration.name),
                                ));
                            }
                            if !valid_access {
                                errors.push(Diagnostic::error(
                                    "HRT3026",
                                    format!(
                                        "function '{}', block {}: {:?} access is incompatible with ownership of local '{}' ({})",
                                        function.name, block.id.0, access, declaration.name, ty
                                    ),
                                ));
                            }
                        }
                        Some(_) => errors.push(Diagnostic::error(
                            "HRT3015",
                            format!(
                                "function '{}', block {}: load type does not match local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                        None => errors.push(Diagnostic::error(
                            "HRT3016",
                            format!(
                                "function '{}', block {}: unknown local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::ReadPlace { result, place, ty } => {
                    if !locals.contains_key(&place.local) {
                        errors.push(Diagnostic::error(
                            "HRT3057",
                            format!(
                                "function '{}', block {}: read place refers to unknown local {}",
                                function.name, block.id.0, place.local.0
                            ),
                        ));
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::DereferenceReference {
                    result,
                    local,
                    borrow,
                    kind,
                    ty,
                } => {
                    let referent =
                        locals
                            .get(local)
                            .and_then(|declaration| match (&declaration.ty, kind) {
                                (Type::Borrow(inner), BorrowKind::Shared)
                                | (Type::MutableBorrow(inner), BorrowKind::Mutable) => {
                                    Some(inner.as_ref())
                                }
                                _ => None,
                            });
                    let binding_valid = function.reference_bindings.iter().any(|binding| {
                        binding.local == *local
                            && binding.borrow == *borrow
                            && binding.kind == *kind
                    });
                    if referent != Some(ty) || !binding_valid {
                        errors.push(Diagnostic::error("HRT3056", format!("function '{}', block {}: dereference has invalid referent type or loan provenance", function.name, block.id.0)));
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::ReferenceRead {
                    result,
                    local,
                    borrow,
                    kind,
                    ty,
                } => {
                    let binding_valid = function.reference_bindings.iter().any(|binding| {
                        binding.local == *local
                            && binding.borrow == *borrow
                            && binding.kind == *kind
                    });
                    let type_valid = locals
                        .get(local)
                        .is_some_and(|declaration| declaration.ty == *ty);
                    if !binding_valid || !type_valid {
                        errors.push(Diagnostic::error(
                            "HRT3051",
                            format!("function '{}', block {}: reference read for local {} has invalid loan provenance or type", function.name, block.id.0, local.0),
                        ));
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::StoreLocal { local, value } => {
                    let value_type = values.get(value);
                    match locals.get(local) {
                        Some(declaration) if value_type == Some(&declaration.ty) => {}
                        Some(_) => errors.push(Diagnostic::error(
                            "HRT3017",
                            format!(
                                "function '{}', block {}: store value has wrong type for local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                        None => errors.push(Diagnostic::error(
                            "HRT3016",
                            format!(
                                "function '{}', block {}: store to unknown local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                    }
                    if value_type.is_none() {
                        report_undefined_value(*value, function, block, errors);
                    }
                }
                Instruction::BorrowLocal {
                    result,
                    borrow,
                    place,
                    kind,
                    region,
                    parent,
                }
                | Instruction::CreateReference {
                    result,
                    borrow,
                    place,
                    kind,
                    region,
                    parent,
                    ..
                } => {
                    if !locals.contains_key(&place.local) {
                        errors.push(Diagnostic::error(
                            "HRT3030",
                            format!(
                                "function '{}', block {}: borrow references unknown local {}",
                                function.name, block.id.0, place.local.0
                            ),
                        ));
                    }
                    if region.start != block.id && !blocks.contains_key(&region.start) {
                        errors.push(Diagnostic::error(
                            "HRT3031",
                            format!(
                                "function '{}': borrow {:?} has an invalid region start",
                                function.name, borrow
                            ),
                        ));
                    }
                    if !blocks.contains_key(&region.end) {
                        errors.push(Diagnostic::error(
                            "HRT3031",
                            format!(
                                "function '{}': borrow {:?} has an invalid region end",
                                function.name, borrow
                            ),
                        ));
                    }
                    if !function.borrows.iter().any(|record| {
                        record.id == *borrow
                            && record.place == *place
                            && record.kind == *kind
                            && record.region == *region
                            && record.parent == *parent
                    }) {
                        errors.push(Diagnostic::error(
                            "HRT3032",
                            format!(
                                "function '{}': BorrowLocal {:?} has no matching loan metadata",
                                function.name, borrow
                            ),
                        ));
                    }
                    let referent_type = locals
                        .get(&place.local)
                        .map(|local| {
                            if place.projections.last() == Some(&Projection::Dereference) {
                                match &local.ty {
                                    Type::Borrow(inner) | Type::MutableBorrow(inner) => {
                                        inner.as_ref().clone()
                                    }
                                    other => other.clone(),
                                }
                            } else {
                                local.ty.clone()
                            }
                        })
                        .unwrap_or(Type::Error);
                    let reference_type = match kind {
                        BorrowKind::Shared => Type::Borrow(Box::new(referent_type)),
                        BorrowKind::Mutable => Type::MutableBorrow(Box::new(referent_type)),
                    };
                    define_value(
                        &mut values,
                        *result,
                        &reference_type,
                        function,
                        block,
                        errors,
                    );
                }
                Instruction::EndBorrow { borrow } => {
                    if !function.borrows.iter().any(|record| record.id == *borrow) {
                        errors.push(Diagnostic::error(
                            "HRT3033",
                            format!(
                                "function '{}', block {}: end of unknown borrow {:?}",
                                function.name, block.id.0, borrow
                            ),
                        ));
                    }
                }
                Instruction::UnbindReference { local, borrow } => {
                    let valid_local = locals.get(local).is_some_and(|item| {
                        matches!(item.ty, Type::Borrow(_) | Type::MutableBorrow(_))
                    });
                    if !valid_local || !function.borrows.iter().any(|record| record.id == *borrow) {
                        errors.push(Diagnostic::error(
                            "HRT3055",
                            format!("function '{}', block {}: UnbindReference has an invalid local or unknown loan {:?}", function.name, block.id.0, borrow),
                        ));
                    }
                }
                Instruction::CopyReference {
                    source,
                    destination,
                    borrow,
                }
                | Instruction::MoveReference {
                    source,
                    destination,
                    borrow,
                } => {
                    let source_type = locals.get(source).map(|local| &local.ty);
                    let destination_type = locals.get(destination).map(|local| &local.ty);
                    let expected_kind = match instruction {
                        Instruction::CopyReference { .. } => BorrowKind::Shared,
                        Instruction::MoveReference { .. } => BorrowKind::Mutable,
                        _ => unreachable!(),
                    };
                    let compatible = match (source_type, destination_type, expected_kind) {
                        (
                            Some(Type::Borrow(source_inner)),
                            Some(Type::Borrow(destination_inner)),
                            BorrowKind::Shared,
                        )
                        | (
                            Some(Type::MutableBorrow(source_inner)),
                            Some(Type::MutableBorrow(destination_inner)),
                            BorrowKind::Mutable,
                        ) => source_inner == destination_inner,
                        _ => false,
                    };
                    if !compatible
                        || !function
                            .borrows
                            .iter()
                            .any(|loan| loan.id == *borrow && loan.kind == expected_kind)
                    {
                        errors.push(Diagnostic::error("HRT3044", format!(
                            "function '{}', block {}: reference transfer does not match reference types or loan identity", function.name, block.id.0
                        )));
                    }
                }
                Instruction::MovePlace { place } | Instruction::StorePlace { place, .. } => {
                    if !locals.contains_key(&place.local) {
                        errors.push(Diagnostic::error("HRT3061", format!("function '{}', block {}: place operation references unknown local {}", function.name, block.id.0, place.local.0)));
                    }
                    if let Instruction::StorePlace { value, .. } = instruction {
                        if !values.contains_key(value) {
                            report_undefined_value(*value, function, block, errors);
                        }
                    }
                }
                Instruction::BorrowUse { borrow } => {
                    if !function.borrows.iter().any(|record| record.id == *borrow) {
                        errors.push(Diagnostic::error(
                            "HRT3069",
                            format!(
                                "function '{}', block {}: call uses unknown borrow {:?}",
                                function.name, block.id.0, borrow
                            ),
                        ));
                    }
                }
                Instruction::DropLocal { local } => match locals.get(local) {
                    Some(declaration) if declaration.ty.properties().needs_drop => {}
                    Some(_) => errors.push(Diagnostic::error(
                        "HRT3065",
                        format!(
                            "function '{}', block {}: DropLocal used for non-dropping local {}",
                            function.name, block.id.0, local.0
                        ),
                    )),
                    None => errors.push(Diagnostic::error(
                        "HRT3066",
                        format!(
                            "function '{}', block {}: DropLocal references unknown local {}",
                            function.name, block.id.0, local.0
                        ),
                    )),
                },
                Instruction::DropPlace { place } => {
                    if !locals
                        .get(&place.local)
                        .is_some_and(|local| local.ty.properties().needs_drop)
                    {
                        errors.push(Diagnostic::error("HRT3067", format!("function '{}', block {}: DropPlace has unknown or non-dropping owner local {}", function.name, block.id.0, place.local.0)));
                    }
                }
                Instruction::MutatePlace { place } => {
                    if !locals.contains_key(&place.local) {
                        errors.push(Diagnostic::error(
                            "HRT3030",
                            format!(
                                "function '{}', block {}: mutation references unknown local {}",
                                function.name, block.id.0, place.local.0
                            ),
                        ));
                    }
                }
                Instruction::Binary {
                    result,
                    op,
                    ty,
                    left,
                    right,
                } => {
                    let left_type = values.get(left);
                    let right_type = values.get(right);
                    if left_type.is_none() {
                        report_undefined_value(*left, function, block, errors);
                    }
                    if right_type.is_none() {
                        report_undefined_value(*right, function, block, errors);
                    }
                    if let (Some(lhs), Some(rhs)) = (left_type, right_type) {
                        let expected = binary_result_type(*op, lhs, rhs);
                        if expected.as_ref() != Some(ty) {
                            errors.push(Diagnostic::error(
                                "HRT3018",
                                format!("function '{}', block {}: invalid result type {ty} for {op:?} operands {lhs} and {rhs}", function.name, block.id.0),
                            ));
                        }
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Unary {
                    result,
                    op,
                    ty,
                    value,
                } => {
                    let operand_type = values.get(value);
                    if operand_type.is_none() {
                        report_undefined_value(*value, function, block, errors);
                    }
                    if let Some(actual) = operand_type {
                        let valid = match op {
                            UnaryOperator::Not => *actual == Type::Bool && *ty == Type::Bool,
                            UnaryOperator::Positive | UnaryOperator::Negative => {
                                actual == ty && matches!(actual, Type::Int | Type::Float)
                            }
                        };
                        if !valid {
                            errors.push(Diagnostic::error(
                                "HRT3019",
                                format!(
                                    "function '{}', block {}: invalid unary {op:?} for {actual}",
                                    function.name, block.id.0
                                ),
                            ));
                        }
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Compare {
                    result,
                    op: _,
                    left,
                    right,
                } => {
                    let left_type = values.get(left);
                    let right_type = values.get(right);
                    if left_type.is_none() {
                        report_undefined_value(*left, function, block, errors);
                    }
                    if right_type.is_none() {
                        report_undefined_value(*right, function, block, errors);
                    }
                    if let (Some(lhs), Some(rhs)) = (left_type, right_type)
                        && (lhs != rhs
                            || !matches!(lhs, Type::Int | Type::Float | Type::Bool | Type::Str))
                    {
                        errors.push(Diagnostic::error("HRT3020", format!("function '{}', block {}: incompatible comparison operands {lhs} and {rhs}", function.name, block.id.0)));
                    }
                    define_value(&mut values, *result, &Type::Bool, function, block, errors);
                }
                Instruction::Call {
                    result,
                    function: callee,
                    arguments,
                    returns,
                } => {
                    let mut actual_types = Vec::with_capacity(arguments.len());
                    for operand in arguments {
                        match values.get(operand) {
                            Some(ty) => actual_types.push(ty.clone()),
                            None => {
                                report_undefined_value(*operand, function, block, errors);
                            }
                        }
                    }
                    if matches!(returns, Type::Borrow(_) | Type::MutableBorrow(_)) {
                        errors.push(Diagnostic::error("HRT3063", format!("function '{}', block {}: call to '{callee}' returns a borrowed reference without a supported lifetime contract", function.name, block.id.0)));
                    }
                    if let Some(signature) = functions.get(callee.as_str()) {
                        if actual_types != signature.parameters || *returns != signature.returns {
                            errors.push(Diagnostic::error("HRT3021", format!("function '{}', block {}: call signature mismatch for '{callee}'", function.name, block.id.0)));
                        }
                    } else if !verify_builtin_call(callee, &actual_types, returns) {
                        errors.push(Diagnostic::error("HRT3006", format!("function '{}': call to unknown function or invalid builtin '{callee}'", function.name)));
                    }
                    match (result, returns) {
                        (Some(_id), Type::None) => errors.push(Diagnostic::error("HRT3022", format!("function '{}', block {}: None-returning call '{callee}' must not define an SSA result", function.name, block.id.0))),
                        (Some(id), ty) => define_value(&mut values, *id, ty, function, block, errors),
                        (None, Type::None) => {}
                        (None, _) => errors.push(Diagnostic::error("HRT3023", format!("function '{}', block {}: non-None call '{callee}' is missing its result", function.name, block.id.0))),
                    }
                }
            }
        }
        let targets: Vec<BlockId> = match &block.terminator {
            Terminator::Jump(target) => vec![*target],
            Terminator::Branch {
                condition,
                then_block,
                else_block,
            } => {
                if !matches!(values.get(condition), Some(Type::Bool)) {
                    errors.push(Diagnostic::error(
                        "HRT3007",
                        format!(
                            "function '{}', block {}: branch condition must be bool",
                            function.name, block.id.0
                        ),
                    ));
                }
                vec![*then_block, *else_block]
            }
            Terminator::Return(value) => {
                if let Some(id) = value
                    && matches!(
                        values.get(id),
                        Some(Type::Borrow(_) | Type::MutableBorrow(_))
                    )
                {
                    errors.push(Diagnostic::error("HRT3064", format!("function '{}', block {}: returning a reference would allow it to escape its verified owner lifetime", function.name, block.id.0)));
                }
                match (value, &function.returns) {
                    (None, Type::None) => {}
                    (Some(id), expected) if values.get(id) == Some(expected) => {}
                    (Some(id), _) => errors.push(Diagnostic::error("HRT3008", format!("function '{}', block {}: return value %{} is missing or has the wrong type", function.name, block.id.0, id))),
                    (None, _) => errors.push(Diagnostic::error("HRT3009", format!("function '{}', block {}: missing return value", function.name, block.id.0))),
                }
                Vec::new()
            }
            Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                errors.push(Diagnostic::error(
                    "HRT3010",
                    format!(
                        "function '{}', block {}: branch target {} does not exist",
                        function.name, block.id.0, target.0
                    ),
                ));
            }
        }
    }

    // Loan identities and conflicts are verified independently of frontend
    // assumptions. This verifier is conservative for unsupported projections.
    verify_borrow_dataflow(function, &blocks, errors);
    verify_reference_binding_dataflow(function, &blocks, errors);

    // Ownership dataflow is independent of the frontend checker. Propagate
    // initialization states through the CFG until loops reach a fixed point.
    verify_ownership_dataflow(function, &blocks, errors);
    verify_move_path_dataflow(function, &blocks, errors);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocalState {
    Uninitialized,
    Initialized,
    Moved,
    MaybeInitialized,
}

fn merge_local_state(left: LocalState, right: LocalState) -> LocalState {
    if left == right {
        left
    } else {
        LocalState::MaybeInitialized
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ActiveLoan {
    record: BorrowRecord,
    suspended: bool,
}

fn block_reaches(blocks: &BTreeMap<BlockId, &BasicBlock>, start: BlockId, target: BlockId) -> bool {
    let mut pending = vec![start];
    let mut visited = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if current == target {
            return true;
        }
        if !visited.insert(current) {
            continue;
        }
        let Some(block) = blocks.get(&current) else {
            continue;
        };
        match block.terminator {
            Terminator::Jump(next) => pending.push(next),
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => {
                pending.push(then_block);
                pending.push(else_block);
            }
            Terminator::Return(_) | Terminator::Unreachable => {}
        }
    }
    false
}

#[allow(clippy::too_many_lines)]
fn verify_borrow_dataflow(
    function: &Function,
    blocks: &BTreeMap<BlockId, &BasicBlock>,
    errors: &mut Vec<Diagnostic>,
) {
    let mut records = BTreeMap::new();
    for record in &function.borrows {
        if records.insert(record.id, record).is_some() {
            errors.push(Diagnostic::error(
                "HRT3034",
                format!(
                    "function '{}': duplicate borrow identity {:?}",
                    function.name, record.id
                ),
            ));
        }
        if let Some(parent) = record.parent
            && !function
                .borrows
                .iter()
                .any(|candidate| candidate.id == parent)
        {
            errors.push(Diagnostic::error(
                "HRT3035",
                format!(
                    "function '{}': borrow {:?} refers to unknown parent {:?}",
                    function.name, record.id, parent
                ),
            ));
        }
        if record.region.start == record.region.end {
            // A single-block region is valid. This branch intentionally only
            // documents that the endpoint is inclusive for this first MIR form.
        }
    }

    // When NLL has emitted explicit path-sensitive EndBorrow instructions,
    // they are the authoritative endpoints. The single `region.end` field is
    // only a fallback for loans whose lifetime is still represented implicitly.
    let explicit_end_borrows = function
        .blocks
        .iter()
        .flat_map(|block| block.instructions.iter())
        .filter_map(|instruction| match instruction {
            Instruction::EndBorrow { borrow } => Some(*borrow),
            _ => None,
        })
        .collect::<BTreeSet<_>>();

    // Loan state is propagated as a forward may-analysis. The union at a CFG
    // join is conservative: a loan active on either incoming path is treated
    // as active after the join. EndBorrow must be present on every path before
    // a conflicting operation is accepted.
    let mut incoming = BTreeMap::<BlockId, BTreeMap<BorrowId, ActiveLoan>>::new();
    incoming.insert(function.entry, BTreeMap::new());
    let mut pending = vec![function.entry];
    let mut reported = BTreeSet::new();
    let limit = blocks
        .len()
        .saturating_mul(function.borrows.len().max(1))
        .saturating_mul(16)
        .max(64);
    let mut iterations = 0usize;

    while let Some(block_id) = pending.pop() {
        iterations += 1;
        if iterations > limit {
            errors.push(Diagnostic::error(
                "HRT3036",
                format!(
                    "function '{}': borrow dataflow did not converge",
                    function.name
                ),
            ));
            return;
        }
        let Some(block) = blocks.get(&block_id) else {
            continue;
        };
        let mut state = incoming.get(&block_id).cloned().unwrap_or_default();

        for instruction in &block.instructions {
            match instruction {
                Instruction::BorrowLocal {
                    borrow,
                    place,
                    kind,
                    parent,
                    ..
                }
                | Instruction::CreateReference {
                    borrow,
                    place,
                    kind,
                    parent,
                    ..
                } => {
                    let Some(record) = records.get(borrow) else {
                        continue;
                    };
                    if record.region.start != block_id
                        && reported.insert((block_id, *borrow, "wrong-region-start"))
                    {
                        errors.push(Diagnostic::error(
                            "HRT3031",
                            format!(
                                "function '{}', block {}: loan {:?} must be created in its declared start block {}",
                                function.name, block_id.0, borrow, record.region.start.0
                            ),
                        ));
                    }
                    if !explicit_end_borrows.contains(borrow)
                        && (!blocks.contains_key(&record.region.end)
                            || !block_reaches(blocks, block_id, record.region.end))
                        && reported.insert((block_id, *borrow, "unreachable-region-end"))
                    {
                        errors.push(Diagnostic::error(
                            "HRT3031",
                            format!(
                                "function '{}', block {}: loan {:?} has an unreachable or invalid region end block {}",
                                function.name, block_id.0, borrow, record.region.end.0
                            ),
                        ));
                    }
                    let mut valid_parent = true;
                    if let Some(parent_id) = parent {
                        match state.get_mut(parent_id) {
                            Some(parent_loan)
                                if parent_loan.record.place.overlaps(place)
                                    && (parent_loan.record.kind == BorrowKind::Mutable
                                        || (*kind == BorrowKind::Shared
                                            && parent_loan.record.kind == BorrowKind::Shared)) =>
                            {
                                if parent_loan.record.kind == BorrowKind::Mutable {
                                    parent_loan.suspended = true;
                                }
                            }
                            Some(_) => {
                                valid_parent = false;
                                if reported.insert((block_id, *borrow, "parent")) {
                                    errors.push(Diagnostic::error("HRT3037", format!(
                                        "function '{}', block {}: invalid reborrow parent for loan {:?}",
                                        function.name, block_id.0, borrow
                                    )));
                                }
                            }
                            None => {
                                valid_parent = false;
                                if reported.insert((block_id, *borrow, "inactive-parent")) {
                                    errors.push(Diagnostic::error("HRT3037", format!(
                                        "function '{}', block {}: reborrow {:?} requires an active parent loan",
                                        function.name, block_id.0, borrow
                                    )));
                                }
                            }
                        }
                    }
                    for (active_id, active) in &state {
                        if !valid_parent
                            || Some(*active_id) == *parent
                            || active.suspended
                            || !active.record.place.overlaps(place)
                        {
                            continue;
                        }
                        let conflict = matches!(
                            (active.record.kind, kind),
                            (
                                BorrowKind::Shared | BorrowKind::Mutable,
                                BorrowKind::Mutable
                            ) | (BorrowKind::Mutable, BorrowKind::Shared)
                        );
                        if conflict && reported.insert((block_id, *borrow, "conflict")) {
                            errors.push(Diagnostic::error("HRT3038", format!(
                                "function '{}', block {}: {:?} borrow conflicts with active {:?} loan {:?} on local place {}",
                                function.name, block_id.0, kind, active.record.kind, active_id, place.local.0
                            )));
                        }
                    }
                    if state.contains_key(borrow)
                        && reported.insert((block_id, *borrow, "duplicate-active"))
                    {
                        errors.push(Diagnostic::error("HRT3034", format!(
                            "function '{}', block {}: loan {:?} is created more than once while active",
                            function.name, block_id.0, borrow
                        )));
                    }
                    state.insert(
                        *borrow,
                        ActiveLoan {
                            record: (*record).clone(),
                            suspended: false,
                        },
                    );
                }
                Instruction::BorrowUse { borrow }
                | Instruction::ReferenceRead { borrow, .. }
                | Instruction::DereferenceReference { borrow, .. } => {
                    if !state.contains_key(borrow)
                        && reported.insert((block_id, *borrow, "reference-read-inactive"))
                    {
                        errors.push(Diagnostic::error(
                            "HRT3052",
                            format!(
                                "function '{}', block {}: reference read uses inactive loan {:?}",
                                function.name, block_id.0, borrow
                            ),
                        ));
                    }
                }
                Instruction::EndBorrow { borrow } => {
                    if state.remove(borrow).is_none()
                        && reported.insert((block_id, *borrow, "end-inactive"))
                    {
                        errors.push(Diagnostic::error(
                            "HRT3039",
                            format!(
                                "function '{}', block {}: loan {:?} is ended when it is not active",
                                function.name, block_id.0, borrow
                            ),
                        ));
                    }
                    // A child ending resumes its parent only when no other
                    // active child of that parent remains.
                    let parents_to_resume = state
                        .values()
                        .filter(|active| active.suspended)
                        .map(|active| active.record.id)
                        .filter(|parent_id| {
                            !state
                                .values()
                                .any(|candidate| candidate.record.parent == Some(*parent_id))
                        })
                        .collect::<Vec<_>>();
                    for parent_id in parents_to_resume {
                        if let Some(parent) = state.get_mut(&parent_id) {
                            parent.suspended = false;
                        }
                    }
                }
                Instruction::MutatePlace { place } => {
                    for (loan_id, active) in &state {
                        if active.record.place.overlaps(place)
                            && !active.suspended
                            && reported.insert((block_id, *loan_id, "mutation"))
                        {
                            errors.push(Diagnostic::error("HRT3040", format!(
                                "function '{}', block {}: mutation of local {} conflicts with active {:?} loan {:?}",
                                function.name, block_id.0, place.local.0, active.record.kind, loan_id
                            )));
                        }
                    }
                }
                Instruction::LoadLocal {
                    local,
                    access: LocalAccess::Move,
                    ..
                } => {
                    let place = Place::local(*local);
                    for (loan_id, active) in &state {
                        if active.record.place.overlaps(&place)
                            && !active.suspended
                            && reported.insert((block_id, *loan_id, "move"))
                        {
                            errors.push(Diagnostic::error("HRT3041", format!(
                                "function '{}', block {}: move of local {} conflicts with active {:?} loan {:?}",
                                function.name, block_id.0, local.0, active.record.kind, loan_id
                            )));
                        }
                    }
                }
                _ => {}
            }
        }

        // Loan regions are explicit endpoints. At their end block, end-of-block
        // expiration is applied after all instructions in that block. This is
        // not NLL: it is an explicit MIR region contract until liveness lowering
        // inserts accurate EndBorrow instructions.
        for (loan_id, loan) in &state.clone() {
            if !explicit_end_borrows.contains(loan_id) && loan.record.region.end == block_id {
                state.remove(loan_id);
            }
        }

        let targets: Vec<BlockId> = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                continue;
            }
            let changed = if let Some(existing) = incoming.get_mut(&target) {
                let mut changed = false;
                for (loan_id, loan) in &state {
                    if let Some(previous) = existing.get(loan_id) {
                        let merged_suspended = previous.suspended && loan.suspended;
                        if merged_suspended != previous.suspended {
                            existing.get_mut(loan_id).expect("entry exists").suspended =
                                merged_suspended;
                            changed = true;
                        }
                    } else {
                        existing.insert(*loan_id, loan.clone());
                        changed = true;
                    }
                }
                changed
            } else {
                incoming.insert(target, state.clone());
                true
            };
            if changed {
                pending.push(target);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReferenceBindingState {
    Empty,
    Bound(BorrowId),
    Moved,
    MaybeBound,
}

fn merge_reference_binding_state(
    left: ReferenceBindingState,
    right: ReferenceBindingState,
) -> ReferenceBindingState {
    if left == right {
        left
    } else {
        ReferenceBindingState::MaybeBound
    }
}

/// Verify reference identity propagation through local slots independently
/// of frontend assumptions. Only explicit loan creation and reference transfer
/// operations can initialize reference-valued locals.
#[allow(clippy::too_many_lines)]
fn verify_reference_binding_dataflow(
    function: &Function,
    blocks: &BTreeMap<BlockId, &BasicBlock>,
    errors: &mut Vec<Diagnostic>,
) {
    if !blocks.contains_key(&function.entry) {
        return;
    }
    let ref_locals = function
        .locals
        .iter()
        .filter(|local| matches!(local.ty, Type::Borrow(_) | Type::MutableBorrow(_)))
        .map(|local| local.id)
        .collect::<BTreeSet<_>>();
    if ref_locals.is_empty() {
        return;
    }

    let mut incoming = BTreeMap::<BlockId, BTreeMap<LocalId, ReferenceBindingState>>::new();
    incoming.insert(
        function.entry,
        ref_locals
            .iter()
            .map(|local| {
                let imported = function
                    .locals
                    .iter()
                    .find(|item| item.id == *local)
                    .is_some_and(|item| item.parameter_index.is_some())
                    .then(|| {
                        function
                            .reference_bindings
                            .iter()
                            .find(|binding| binding.local == *local)
                            .map(|binding| binding.borrow)
                    })
                    .flatten();
                (
                    *local,
                    imported.map_or(ReferenceBindingState::Empty, ReferenceBindingState::Bound),
                )
            })
            .collect(),
    );
    let mut pending = vec![function.entry];
    let mut reported = BTreeSet::new();
    let mut iterations = 0usize;
    let limit = blocks
        .len()
        .saturating_mul(ref_locals.len().max(1))
        .saturating_mul(16)
        .max(64);

    while let Some(block_id) = pending.pop() {
        iterations += 1;
        if iterations > limit {
            errors.push(Diagnostic::error(
                "HRT3045",
                format!(
                    "function '{}': reference-binding dataflow did not converge",
                    function.name
                ),
            ));
            return;
        }
        let Some(block) = blocks.get(&block_id) else {
            continue;
        };
        let mut state = incoming.get(&block_id).cloned().unwrap_or_default();
        for instruction in &block.instructions {
            match instruction {
                Instruction::BorrowLocal { result, borrow, .. } => {
                    let _ = (result, borrow);
                }
                Instruction::CreateReference {
                    destination,
                    borrow,
                    ..
                } => {
                    state.insert(*destination, ReferenceBindingState::Bound(*borrow));
                }
                Instruction::UnbindReference { local, borrow } => {
                    if matches!(
                        state.get(local),
                        Some(ReferenceBindingState::Bound(active)) if active == borrow
                    ) || (state.get(local) == Some(&ReferenceBindingState::MaybeBound)
                        && function
                            .reference_bindings
                            .iter()
                            .any(|binding| binding.local == *local && binding.borrow == *borrow))
                    {
                        state.insert(*local, ReferenceBindingState::Moved);
                    } else if reported.insert((block_id, *local, "unbind-reference")) {
                        errors.push(Diagnostic::error(
                            "HRT3055",
                            format!("function '{}', block {}: cannot overwrite reference local {} without its active loan {:?}", function.name, block_id.0, local.0, borrow),
                        ));
                    }
                }
                Instruction::CopyReference {
                    source,
                    destination,
                    borrow,
                } => {
                    match state
                        .get(source)
                        .copied()
                        .unwrap_or(ReferenceBindingState::Empty)
                    {
                        ReferenceBindingState::Bound(active) if active == *borrow => {
                            state.insert(*destination, ReferenceBindingState::Bound(*borrow));
                        }
                        _ if reported.insert((block_id, *source, "copy-reference")) => {
                            errors.push(Diagnostic::error("HRT3046", format!("function '{}', block {}: copy from unbound or stale shared reference local {}", function.name, block_id.0, source.0)));
                        }
                        _ => {}
                    }
                }
                Instruction::MoveReference {
                    source,
                    destination,
                    borrow,
                } => {
                    match state
                        .get(source)
                        .copied()
                        .unwrap_or(ReferenceBindingState::Empty)
                    {
                        ReferenceBindingState::Bound(active) if active == *borrow => {
                            state.insert(*source, ReferenceBindingState::Moved);
                            state.insert(*destination, ReferenceBindingState::Bound(*borrow));
                        }
                        _ if reported.insert((block_id, *source, "move-reference")) => {
                            errors.push(Diagnostic::error("HRT3047", format!("function '{}', block {}: move from unbound or stale mutable reference local {}", function.name, block_id.0, source.0)));
                        }
                        _ => {}
                    }
                }
                Instruction::EndBorrow { borrow } => {
                    for binding in &mut state {
                        if *binding.1 == ReferenceBindingState::Bound(*borrow) {
                            *binding.1 = ReferenceBindingState::Moved;
                        }
                    }
                }
                Instruction::ReferenceRead {
                    local,
                    borrow,
                    kind,
                    ..
                }
                | Instruction::DereferenceReference {
                    local,
                    borrow,
                    kind,
                    ..
                } => {
                    if state.get(local) != Some(&ReferenceBindingState::Bound(*borrow))
                        && reported.insert((block_id, *local, "reference-read-binding"))
                    {
                        let code = if state.get(local) == Some(&ReferenceBindingState::Moved) {
                            "HRT3049"
                        } else {
                            "HRT3053"
                        };
                        errors.push(Diagnostic::error(
                            code,
                            format!("function '{}', block {}: reference read from local {} does not match its active loan {:?} ({:?})", function.name, block_id.0, local.0, borrow, kind),
                        ));
                    }
                }
                Instruction::StoreLocal { local, value } if ref_locals.contains(local) => {
                    let created = block
                        .instructions
                        .iter()
                        .find_map(|candidate| match candidate {
                            Instruction::BorrowLocal { result, borrow, .. } if result == value => {
                                Some(*borrow)
                            }
                            _ => None,
                        });
                    if let Some(borrow) = created {
                        state.insert(*local, ReferenceBindingState::Bound(borrow));
                    } else if reported.insert((block_id, *local, "implicit-reference-store")) {
                        errors.push(Diagnostic::error("HRT3048", format!("function '{}', block {}: reference local {} requires explicit loan creation or reference transfer", function.name, block_id.0, local.0)));
                    }
                }
                Instruction::LoadLocal { local, access, .. } if ref_locals.contains(local) => {
                    if !matches!(state.get(local), Some(ReferenceBindingState::Bound(_)))
                        && reported.insert((block_id, *local, "reference-load"))
                    {
                        errors.push(Diagnostic::error("HRT3049", format!("function '{}', block {}: reference local {} is uninitialized, moved or maybe bound", function.name, block_id.0, local.0)));
                    }
                    if *access == LocalAccess::Move {
                        state.insert(*local, ReferenceBindingState::Moved);
                    }
                }
                _ => {}
            }
        }
        let targets: Vec<BlockId> = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                continue;
            }
            let changed = if let Some(existing) = incoming.get_mut(&target) {
                let mut changed = false;
                for local in &ref_locals {
                    let old = existing
                        .get(local)
                        .copied()
                        .unwrap_or(ReferenceBindingState::Empty);
                    let new = merge_reference_binding_state(
                        old,
                        state
                            .get(local)
                            .copied()
                            .unwrap_or(ReferenceBindingState::Empty),
                    );
                    if old != new {
                        existing.insert(*local, new);
                        changed = true;
                    }
                }
                changed
            } else {
                incoming.insert(target, state.clone());
                true
            };
            if changed {
                pending.push(target);
            }
        }
    }
}

fn merge_init_state(left: InitState, right: InitState) -> InitState {
    if left == right {
        left
    } else {
        InitState::MaybeInitialized
    }
}

fn verify_move_path_dataflow(
    function: &Function,
    blocks: &BTreeMap<BlockId, &BasicBlock>,
    errors: &mut Vec<Diagnostic>,
) {
    if !blocks.contains_key(&function.entry) {
        return;
    }
    let tree = MovePathTree::for_function(function);
    if tree.paths.is_empty() {
        return;
    }
    let mut initial = BTreeMap::new();
    for path in &tree.paths {
        let initialized = function
            .locals
            .iter()
            .any(|local| local.id == path.place.local && local.parameter_index.is_some());
        initial.insert(
            path.id,
            if initialized {
                InitState::Initialized
            } else {
                InitState::Uninitialized
            },
        );
    }
    let mut incoming = BTreeMap::from([(function.entry, initial)]);
    let mut pending = vec![function.entry];
    let mut reported = BTreeSet::new();
    let limit = blocks
        .len()
        .saturating_mul(tree.paths.len().max(1))
        .saturating_mul(8)
        .max(32);
    let mut iterations = 0usize;
    while let Some(block_id) = pending.pop() {
        iterations += 1;
        if iterations > limit {
            errors.push(Diagnostic::error(
                "HRT3058",
                format!(
                    "function '{}': move-path dataflow did not converge",
                    function.name
                ),
            ));
            return;
        }
        let Some(block) = blocks.get(&block_id) else {
            continue;
        };
        let Some(mut state) = incoming.get(&block_id).cloned() else {
            continue;
        };
        for instruction in &block.instructions {
            let (place, operation) = match instruction {
                Instruction::ReadPlace { place, .. } => (place.clone(), 0u8),
                Instruction::MovePlace { place } => (place.clone(), 1u8),
                Instruction::StorePlace { place, .. } => (place.clone(), 2u8),
                Instruction::DropPlace { place } => (place.clone(), 3u8),
                Instruction::DropLocal { local } => (Place::local(*local), 3u8),
                Instruction::LoadLocal { local, access, .. } => (
                    Place::local(*local),
                    if *access == LocalAccess::Move {
                        1u8
                    } else {
                        0u8
                    },
                ),
                Instruction::StoreLocal { local, .. } => (Place::local(*local), 2u8),
                _ => continue,
            };
            let Some(path_id) = tree.id_for(&place) else {
                if reported.insert((block_id, place.clone(), "unknown-path")) {
                    errors.push(Diagnostic::error(
                        "HRT3059",
                        format!(
                            "function '{}', block {}: place has no move-path metadata",
                            function.name, block_id.0
                        ),
                    ));
                }
                continue;
            };
            if operation == 0 {
                let current = state
                    .get(&path_id)
                    .copied()
                    .unwrap_or(InitState::Uninitialized);
                if current != InitState::Initialized
                    && reported.insert((block_id, place.clone(), "read"))
                {
                    errors.push(Diagnostic::error("HRT3060", format!("function '{}', block {}: place rooted at local {} is read while {current:?}", function.name, block_id.0, place.local.0)));
                }
            } else if operation == 1 || operation == 3 {
                let affected = tree
                    .paths
                    .iter()
                    .filter(|candidate| {
                        candidate.id == path_id || is_descendant_of(&tree, candidate.id, path_id)
                    })
                    .map(|candidate| candidate.id)
                    .collect::<Vec<_>>();
                for id in affected {
                    state.insert(id, InitState::Moved);
                }
                let mut parent = tree.paths[path_id.0 as usize].parent;
                while let Some(id) = parent {
                    state.insert(id, InitState::MaybeInitialized);
                    parent = tree.paths[id.0 as usize].parent;
                }
            } else {
                state.insert(path_id, InitState::Initialized);
                if place.projections.is_empty() {
                    for candidate in &tree.paths {
                        if candidate.place.local == place.local {
                            state.insert(candidate.id, InitState::Initialized);
                        }
                    }
                } else {
                    let mut parent = tree.paths[path_id.0 as usize].parent;
                    while let Some(id) = parent {
                        let children = &tree.paths[id.0 as usize].children;
                        let complete = !children.is_empty()
                            && children
                                .iter()
                                .all(|child| state.get(child) == Some(&InitState::Initialized));
                        state.insert(
                            id,
                            if complete {
                                InitState::Initialized
                            } else {
                                InitState::MaybeInitialized
                            },
                        );
                        parent = tree.paths[id.0 as usize].parent;
                    }
                }
            }
        }
        let targets = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                continue;
            }
            let changed = if let Some(existing) = incoming.get_mut(&target) {
                let mut changed = false;
                for path in &tree.paths {
                    let old = existing
                        .get(&path.id)
                        .copied()
                        .unwrap_or(InitState::Uninitialized);
                    let new = merge_init_state(
                        old,
                        state
                            .get(&path.id)
                            .copied()
                            .unwrap_or(InitState::Uninitialized),
                    );
                    if old != new {
                        existing.insert(path.id, new);
                        changed = true;
                    }
                }
                changed
            } else {
                incoming.insert(target, state.clone());
                true
            };
            if changed {
                pending.push(target);
            }
        }
    }
}

fn is_descendant_of(tree: &MovePathTree, candidate: MovePathId, ancestor: MovePathId) -> bool {
    let mut parent = tree.paths[candidate.0 as usize].parent;
    while let Some(id) = parent {
        if id == ancestor {
            return true;
        }
        parent = tree.paths[id.0 as usize].parent;
    }
    false
}

#[allow(clippy::too_many_lines)]
fn verify_ownership_dataflow(
    function: &Function,
    blocks: &BTreeMap<BlockId, &BasicBlock>,
    errors: &mut Vec<Diagnostic>,
) {
    if !blocks.contains_key(&function.entry) {
        return;
    }
    let mut predecessors = BTreeMap::<BlockId, Vec<BlockId>>::new();
    for block in &function.blocks {
        let targets: Vec<BlockId> = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if blocks.contains_key(&target) {
                predecessors.entry(target).or_default().push(block.id);
            }
        }
    }

    let initial: BTreeMap<LocalId, LocalState> = function
        .locals
        .iter()
        .map(|local| {
            (
                local.id,
                if local.parameter_index.is_some() {
                    LocalState::Initialized
                } else {
                    LocalState::Uninitialized
                },
            )
        })
        .collect();
    let mut incoming = BTreeMap::<BlockId, BTreeMap<LocalId, LocalState>>::new();
    incoming.insert(function.entry, initial);
    let mut pending = vec![function.entry];
    let mut reported = BTreeSet::new();
    let mut iterations = 0usize;
    let iteration_limit = function
        .blocks
        .len()
        .saturating_mul(function.locals.len().max(1))
        .saturating_mul(8)
        .max(32);

    while let Some(block_id) = pending.pop() {
        iterations += 1;
        if iterations > iteration_limit {
            errors.push(Diagnostic::error(
                "HRT3027",
                format!(
                    "function '{}': ownership dataflow did not converge",
                    function.name
                ),
            ));
            return;
        }
        let Some(block) = blocks.get(&block_id) else {
            continue;
        };
        let Some(mut state) = incoming.get(&block_id).cloned() else {
            continue;
        };
        for instruction in &block.instructions {
            match instruction {
                Instruction::LoadLocal { local, access, .. } => {
                    let current = state
                        .get(local)
                        .copied()
                        .unwrap_or(LocalState::Uninitialized);
                    if current != LocalState::Initialized {
                        let code = if current == LocalState::Moved {
                            "HRT3028"
                        } else {
                            "HRT3029"
                        };
                        if reported.insert((block_id, *local, code)) {
                            let name = function
                                .locals
                                .iter()
                                .find(|item| item.id == *local)
                                .map_or("<unknown>", |item| item.name.as_str());
                            errors.push(Diagnostic::error(code, format!("function '{}', block {}: local '{}' is read after move or before definite initialization ({current:?})", function.name, block_id.0, name)));
                        }
                    }
                    if *access == LocalAccess::Move {
                        state.insert(*local, LocalState::Moved);
                    }
                }
                Instruction::StoreLocal { local, .. } => {
                    state.insert(*local, LocalState::Initialized);
                }
                Instruction::CreateReference { destination, .. } => {
                    state.insert(*destination, LocalState::Initialized);
                }
                Instruction::UnbindReference { local, .. } => {
                    state.insert(*local, LocalState::Moved);
                }
                Instruction::CopyReference { destination, .. } => {
                    state.insert(*destination, LocalState::Initialized);
                }
                Instruction::MoveReference {
                    source,
                    destination,
                    ..
                } => {
                    state.insert(*source, LocalState::Moved);
                    state.insert(*destination, LocalState::Initialized);
                }
                Instruction::DropLocal { local } => {
                    let current = state
                        .get(local)
                        .copied()
                        .unwrap_or(LocalState::Uninitialized);
                    if current != LocalState::Initialized
                        && reported.insert((block_id, *local, "HRT3068"))
                    {
                        errors.push(Diagnostic::error("HRT3068", format!("function '{}', block {}: cannot drop local {} while it is {current:?}", function.name, block_id.0, local.0)));
                    }
                    state.insert(*local, LocalState::Moved);
                }
                _ => {}
            }
        }
        let targets: Vec<BlockId> = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                continue;
            }
            let next = if target == function.entry {
                // Entry is reached only from its synthetic initial state. A
                // back-edge is merged conservatively with that state.
                let mut merged = incoming
                    .get(&target)
                    .cloned()
                    .unwrap_or_else(|| state.clone());
                for (local, value) in &state {
                    let old = merged
                        .get(local)
                        .copied()
                        .unwrap_or(LocalState::Uninitialized);
                    merged.insert(*local, merge_local_state(old, *value));
                }
                merged
            } else {
                state.clone()
            };
            let changed = if let Some(existing) = incoming.get_mut(&target) {
                let mut changed = false;
                for (local, value) in &next {
                    let old = existing
                        .get(local)
                        .copied()
                        .unwrap_or(LocalState::Uninitialized);
                    let merged = merge_local_state(old, *value);
                    if merged != old {
                        existing.insert(*local, merged);
                        changed = true;
                    }
                }
                changed
            } else {
                incoming.insert(target, next);
                true
            };
            if changed {
                pending.push(target);
            }
        }
    }
}

fn define_value(
    values: &mut BTreeMap<u32, Type>,
    id: u32,
    ty: &Type,
    function: &Function,
    block: &BasicBlock,
    errors: &mut Vec<Diagnostic>,
) {
    if values.insert(id, ty.clone()).is_some() {
        errors.push(Diagnostic::error(
            "HRT3004",
            format!(
                "function '{}', block {}: duplicate SSA value %{}",
                function.name, block.id.0, id
            ),
        ));
    }
}

fn report_undefined_value(
    id: u32,
    function: &Function,
    block: &BasicBlock,
    errors: &mut Vec<Diagnostic>,
) {
    errors.push(Diagnostic::error(
        "HRT3005",
        format!(
            "function '{}', block {}: use of undefined value %{}",
            function.name, block.id.0, id
        ),
    ));
}

fn binary_result_type(op: BinaryOperator, left: &Type, right: &Type) -> Option<Type> {
    if left != right {
        return None;
    }
    match op {
        BinaryOperator::Add if *left == Type::Str => Some(Type::Str),
        BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply
            if matches!(left, Type::Int | Type::Float) =>
        {
            Some(left.clone())
        }
        BinaryOperator::Divide if matches!(left, Type::Int | Type::Float) => Some(Type::Float),
        BinaryOperator::FloorDivide | BinaryOperator::Modulo
            if matches!(left, Type::Int | Type::Float) =>
        {
            Some(left.clone())
        }
        _ => None,
    }
}

fn verify_builtin_call(name: &str, arguments: &[Type], returns: &Type) -> bool {
    match name {
        "print" => {
            *returns == Type::None
                && arguments.iter().all(|ty| {
                    matches!(
                        ty,
                        Type::Int
                            | Type::Float
                            | Type::Bool
                            | Type::Str
                            | Type::Borrow(_)
                            | Type::MutableBorrow(_)
                    )
                })
        }
        "str" => arguments.len() == 1 && *returns == Type::Str,
        "int" => arguments.len() == 1 && *returns == Type::Int,
        "float" => arguments.len() == 1 && *returns == Type::Float,
        "bool" => arguments.len() == 1 && *returns == Type::Bool,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn function(blocks: Vec<BasicBlock>, returns: Type) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns,
                locals: vec![],
                borrows: vec![],
                reference_bindings: vec![],
                blocks,
                entry: BlockId(0),
            }],
        }
    }
    #[test]
    fn partial_move_preserves_sibling_field_and_rejects_whole_place_read() {
        let pair = Type::Named("Pair".into());
        let make_function = |read_whole: bool| Function {
            name: "partial_move".into(),
            parameters: vec![pair.clone()],
            returns: Type::None,
            locals: vec![Local {
                id: LocalId(0),
                name: "value".into(),
                ty: pair.clone(),
                parameter_index: Some(0),
            }],
            borrows: vec![],
            reference_bindings: vec![],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![
                    Instruction::MovePlace {
                        place: Place {
                            local: LocalId(0),
                            projections: vec![Projection::Field(0)],
                        },
                    },
                    Instruction::ReadPlace {
                        result: 0,
                        place: Place {
                            local: LocalId(0),
                            projections: vec![Projection::Field(1)],
                        },
                        ty: Type::Int,
                    },
                ]
                .into_iter()
                .chain(if read_whole {
                    vec![Instruction::ReadPlace {
                        result: 1,
                        place: Place::local(LocalId(0)),
                        ty: pair.clone(),
                    }]
                } else {
                    Vec::new()
                })
                .collect(),
                terminator: Terminator::Return(None),
            }],
            entry: BlockId(0),
        };
        assert!(
            verify_module(&Module {
                functions: vec![make_function(false)]
            })
            .is_ok(),
            "moving one field must preserve an unaffected sibling"
        );
        let diagnostics = verify_module(&Module {
            functions: vec![make_function(true)],
        })
        .expect_err("whole aggregate read after partial move must fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "HRT3060")
        );
    }

    #[test]
    fn rejects_borrowed_return_signature_without_lifetime_contract() {
        let module = function(
            vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(None),
            }],
            Type::Borrow(Box::new(Type::Int)),
        );
        let diagnostics = verify_module(&module)
            .expect_err("borrowed return must require an explicit lifetime contract");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "HRT3062")
        );
    }

    #[test]
    fn reinitializing_moved_field_restores_whole_aggregate() {
        let pair = Type::Named("Pair".into());
        let module = Module {
            functions: vec![Function {
                name: "reinitialize_field".into(),
                parameters: vec![pair.clone()],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "value".into(),
                    ty: pair.clone(),
                    parameter_index: Some(0),
                }],
                borrows: vec![],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::Literal {
                            result: 0,
                            value: LiteralValue::Int(1),
                            ty: Type::Int,
                        },
                        Instruction::MovePlace {
                            place: Place {
                                local: LocalId(0),
                                projections: vec![Projection::Field(0)],
                            },
                        },
                        Instruction::StorePlace {
                            place: Place {
                                local: LocalId(0),
                                projections: vec![Projection::Field(0)],
                            },
                            value: 0,
                        },
                        Instruction::ReadPlace {
                            result: 1,
                            place: Place::local(LocalId(0)),
                            ty: pair,
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(
            verify_module(&module).is_ok(),
            "reinitializing the moved field should restore the aggregate"
        );
    }

    #[test]
    fn builds_parent_child_move_paths_for_projected_places() {
        let function = Function {
            name: "move_paths".into(),
            parameters: vec![],
            returns: Type::None,
            locals: vec![Local {
                id: LocalId(0),
                name: "value".into(),
                ty: Type::Int,
                parameter_index: None,
            }],
            borrows: vec![BorrowRecord {
                id: BorrowId(0),
                place: Place {
                    local: LocalId(0),
                    projections: vec![Projection::Field(1), Projection::Field(2)],
                },
                kind: BorrowKind::Shared,
                region: BorrowRegion {
                    start: BlockId(0),
                    end: BlockId(0),
                },
                parent: None,
            }],
            reference_bindings: vec![],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(None),
            }],
            entry: BlockId(0),
        };
        let tree = MovePathTree::for_function(&function);
        let root = tree.id_for(&Place::local(LocalId(0))).expect("root path");
        let field = tree
            .id_for(&Place {
                local: LocalId(0),
                projections: vec![Projection::Field(1)],
            })
            .expect("first field path");
        let nested = tree
            .id_for(&Place {
                local: LocalId(0),
                projections: vec![Projection::Field(1), Projection::Field(2)],
            })
            .expect("nested field path");
        assert_eq!(tree.paths[field.0 as usize].parent, Some(root));
        assert_eq!(tree.paths[nested.0 as usize].parent, Some(field));
        assert!(tree.paths[root.0 as usize].children.contains(&field));
    }

    #[test]
    fn accepts_a_well_formed_entry_block() {
        let module = function(
            vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Constant {
                    result: 0,
                    ty: Type::Int,
                }],
                terminator: Terminator::Return(Some(0)),
            }],
            Type::Int,
        );
        assert!(verify_module(&module).is_ok());
    }
    #[test]
    fn rejects_move_access_for_copy_local() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![Type::Int],
                returns: Type::Int,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "value".into(),
                    ty: Type::Int,
                    parameter_index: Some(0),
                }],
                borrows: vec![],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![Instruction::LoadLocal {
                        result: 0,
                        local: LocalId(0),
                        ty: Type::Int,
                        access: LocalAccess::Move,
                    }],
                    terminator: Terminator::Return(Some(0)),
                }],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("Copy local cannot be moved");
        assert!(errors.iter().any(|error| error.code == "HRT3026"));
    }

    #[test]
    fn rejects_non_copy_read_after_move_across_cfg_join() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![Type::Bool, Type::Str],
                returns: Type::None,
                locals: vec![
                    Local {
                        id: LocalId(0),
                        name: "condition".into(),
                        ty: Type::Bool,
                        parameter_index: Some(0),
                    },
                    Local {
                        id: LocalId(1),
                        name: "items".into(),
                        ty: Type::Str,
                        parameter_index: Some(1),
                    },
                ],
                borrows: vec![],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![Instruction::LoadLocal {
                            result: 0,
                            local: LocalId(0),
                            ty: Type::Bool,
                            access: LocalAccess::Copy,
                        }],
                        terminator: Terminator::Branch {
                            condition: 0,
                            then_block: BlockId(1),
                            else_block: BlockId(2),
                        },
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![Instruction::LoadLocal {
                            result: 1,
                            local: LocalId(1),
                            ty: Type::Str,
                            access: LocalAccess::Move,
                        }],
                        terminator: Terminator::Jump(BlockId(3)),
                    },
                    BasicBlock {
                        id: BlockId(2),
                        instructions: vec![],
                        terminator: Terminator::Jump(BlockId(3)),
                    },
                    BasicBlock {
                        id: BlockId(3),
                        instructions: vec![Instruction::LoadLocal {
                            result: 2,
                            local: LocalId(1),
                            ty: Type::Str,
                            access: LocalAccess::Move,
                        }],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors =
            verify_module(&module).expect_err("one moved branch makes the join maybe initialized");
        assert!(errors.iter().any(|error| error.code == "HRT3029"));
    }

    #[test]
    fn allows_multiple_shared_loans_of_the_same_local() {
        let place = Place::local(LocalId(0));
        let first = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let second = BorrowRecord {
            id: BorrowId(1),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "shared_loans".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![first.clone(), second.clone()],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: first.id,
                            place: first.place.clone(),
                            kind: first.kind,
                            region: first.region,
                            parent: None,
                        },
                        Instruction::BorrowLocal {
                            result: 1,
                            borrow: second.id,
                            place: second.place.clone(),
                            kind: second.kind,
                            region: second.region,
                            parent: None,
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(verify_module(&module).is_ok());
    }

    #[test]
    fn rejects_loan_created_outside_its_declared_region_start() {
        let place = Place::local(LocalId(0));
        let loan = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(1),
                end: BlockId(1),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "wrong_loan_start".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![loan.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![Instruction::BorrowLocal {
                            result: 0,
                            borrow: loan.id,
                            place: loan.place.clone(),
                            kind: loan.kind,
                            region: loan.region,
                            parent: None,
                        }],
                        terminator: Terminator::Jump(BlockId(1)),
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("loan must begin in declared start block");
        assert!(errors.iter().any(|error| error.code == "HRT3031"));
    }

    #[test]
    fn accepts_shared_reborrow_from_mutable_parent_when_child_ends_first() {
        let place = Place::local(LocalId(0));
        let parent = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Mutable,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let child = BorrowRecord {
            id: BorrowId(1),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: Some(parent.id),
        };
        let module = Module {
            functions: vec![Function {
                name: "shared_reborrow".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![parent.clone(), child.clone()],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: parent.id,
                            place: parent.place.clone(),
                            kind: parent.kind,
                            region: parent.region,
                            parent: None,
                        },
                        Instruction::BorrowLocal {
                            result: 1,
                            borrow: child.id,
                            place: child.place.clone(),
                            kind: child.kind,
                            region: child.region,
                            parent: child.parent,
                        },
                        Instruction::EndBorrow { borrow: child.id },
                        Instruction::EndBorrow { borrow: parent.id },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(verify_module(&module).is_ok());
    }

    #[test]
    fn keeps_loan_active_at_join_when_only_one_predecessor_ends_it() {
        let place = Place::local(LocalId(0));
        let loan = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(3),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "loan_join".into(),
                parameters: vec![Type::Bool, Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![
                    Local {
                        id: LocalId(0),
                        name: "condition".into(),
                        ty: Type::Bool,
                        parameter_index: Some(0),
                    },
                    Local {
                        id: LocalId(1),
                        name: "items".into(),
                        ty: Type::List(Box::new(Type::Int)),
                        parameter_index: Some(1),
                    },
                ],
                borrows: vec![loan.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![
                            Instruction::BorrowLocal {
                                result: 0,
                                borrow: loan.id,
                                place: loan.place.clone(),
                                kind: loan.kind,
                                region: loan.region,
                                parent: None,
                            },
                            Instruction::LoadLocal {
                                result: 1,
                                local: LocalId(0),
                                ty: Type::Bool,
                                access: LocalAccess::Copy,
                            },
                        ],
                        terminator: Terminator::Branch {
                            condition: 1,
                            then_block: BlockId(1),
                            else_block: BlockId(2),
                        },
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![Instruction::EndBorrow { borrow: loan.id }],
                        terminator: Terminator::Jump(BlockId(3)),
                    },
                    BasicBlock {
                        id: BlockId(2),
                        instructions: vec![],
                        terminator: Terminator::Jump(BlockId(3)),
                    },
                    BasicBlock {
                        id: BlockId(3),
                        instructions: vec![Instruction::MutatePlace {
                            place: place.clone(),
                        }],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module)
            .expect_err("loan active on one incoming path must remain active");
        assert!(errors.iter().any(|error| error.code == "HRT3040"));
    }

    #[test]
    fn rejects_shared_and_mutable_loans_of_the_same_local() {
        let place = Place::local(LocalId(0));
        let shared = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let mutable = BorrowRecord {
            id: BorrowId(1),
            place: place.clone(),
            kind: BorrowKind::Mutable,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "borrow_conflict".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![shared.clone(), mutable.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![
                            Instruction::BorrowLocal {
                                result: 0,
                                borrow: shared.id,
                                place: shared.place.clone(),
                                kind: shared.kind,
                                region: shared.region,
                                parent: None,
                            },
                            Instruction::BorrowLocal {
                                result: 1,
                                borrow: mutable.id,
                                place: mutable.place.clone(),
                                kind: mutable.kind,
                                region: mutable.region,
                                parent: None,
                            },
                        ],
                        terminator: Terminator::Jump(BlockId(1)),
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("shared/mutable alias must be rejected");
        assert!(errors.iter().any(|error| error.code == "HRT3038"));
    }

    #[test]
    fn allows_mutation_after_explicit_loan_end() {
        let place = Place::local(LocalId(0));
        let loan = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "end_before_mutate".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![loan.clone()],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: loan.id,
                            place: loan.place.clone(),
                            kind: loan.kind,
                            region: loan.region,
                            parent: None,
                        },
                        Instruction::EndBorrow { borrow: loan.id },
                        Instruction::MutatePlace {
                            place: place.clone(),
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(verify_module(&module).is_ok());
    }

    #[test]
    fn rejects_two_mutable_loans_of_one_place() {
        let place = Place::local(LocalId(0));
        let first = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Mutable,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let second = BorrowRecord {
            id: BorrowId(1),
            place: place.clone(),
            kind: BorrowKind::Mutable,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "two_mut_loans".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![first.clone(), second.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![
                            Instruction::BorrowLocal {
                                result: 0,
                                borrow: first.id,
                                place: first.place.clone(),
                                kind: first.kind,
                                region: first.region,
                                parent: None,
                            },
                            Instruction::BorrowLocal {
                                result: 1,
                                borrow: second.id,
                                place: second.place.clone(),
                                kind: second.kind,
                                region: second.region,
                                parent: None,
                            },
                        ],
                        terminator: Terminator::Jump(BlockId(1)),
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("two mutable aliases must be rejected");
        assert!(errors.iter().any(|error| error.code == "HRT3038"));
    }

    #[test]
    fn rejects_move_while_shared_loan_is_active() {
        let place = Place::local(LocalId(0));
        let loan = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "move_while_borrowed".into(),
                parameters: vec![Type::Str],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "text".into(),
                    ty: Type::Str,
                    parameter_index: Some(0),
                }],
                borrows: vec![loan.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![
                            Instruction::BorrowLocal {
                                result: 0,
                                borrow: loan.id,
                                place: loan.place.clone(),
                                kind: loan.kind,
                                region: loan.region,
                                parent: None,
                            },
                            Instruction::LoadLocal {
                                result: 1,
                                local: LocalId(0),
                                ty: Type::Str,
                                access: LocalAccess::Move,
                            },
                        ],
                        terminator: Terminator::Jump(BlockId(1)),
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("move while borrowed must be rejected");
        assert!(errors.iter().any(|error| error.code == "HRT3041"));
    }

    #[test]
    fn rejects_mutation_while_shared_loan_is_active() {
        let place = Place::local(LocalId(0));
        let loan = BorrowRecord {
            id: BorrowId(0),
            place: place.clone(),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(1),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "mutate_while_borrowed".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "items".into(),
                    ty: Type::List(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![loan.clone()],
                reference_bindings: vec![],
                blocks: vec![
                    BasicBlock {
                        id: BlockId(0),
                        instructions: vec![
                            Instruction::BorrowLocal {
                                result: 0,
                                borrow: loan.id,
                                place: loan.place.clone(),
                                kind: loan.kind,
                                region: loan.region,
                                parent: None,
                            },
                            Instruction::MutatePlace {
                                place: place.clone(),
                            },
                        ],
                        terminator: Terminator::Jump(BlockId(1)),
                    },
                    BasicBlock {
                        id: BlockId(1),
                        instructions: vec![],
                        terminator: Terminator::Return(None),
                    },
                ],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("mutation while borrowed must fail");
        assert!(errors.iter().any(|error| error.code == "HRT3040"));
    }

    #[test]
    fn place_overlap_is_conservative_for_dynamic_indices_and_distinct_for_fields() {
        let root = Place::local(LocalId(0));
        let dynamic = Place {
            local: LocalId(0),
            projections: vec![Projection::DynamicIndex],
        };
        let field_a = Place {
            local: LocalId(0),
            projections: vec![Projection::Field(0)],
        };
        let field_b = Place {
            local: LocalId(0),
            projections: vec![Projection::Field(1)],
        };
        assert!(root.overlaps(&field_a));
        assert!(dynamic.overlaps(&Place {
            local: LocalId(0),
            projections: vec![Projection::ConstantIndex(4)]
        }));
        assert!(!field_a.overlaps(&field_b));
        assert!(!root.overlaps(&Place::local(LocalId(1))));
    }

    #[test]
    fn rejects_missing_entry_block() {
        let module = function(vec![], Type::None);
        let errors = verify_module(&module).expect_err("missing entry must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3003"));
    }
    #[test]
    fn rejects_undefined_values_and_missing_branch_targets() {
        let module = function(
            vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(Some(42)),
            }],
            Type::Int,
        );
        let errors = verify_module(&module).expect_err("undefined return must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3008"));
    }
    #[test]
    fn rejects_non_boolean_branch_condition() {
        let module = function(
            vec![
                BasicBlock {
                    id: BlockId(0),
                    instructions: vec![Instruction::Constant {
                        result: 0,
                        ty: Type::Int,
                    }],
                    terminator: Terminator::Branch {
                        condition: 0,
                        then_block: BlockId(1),
                        else_block: BlockId(1),
                    },
                },
                BasicBlock {
                    id: BlockId(1),
                    instructions: vec![],
                    terminator: Terminator::Return(None),
                },
            ],
            Type::None,
        );
        let errors = verify_module(&module).expect_err("int branch condition must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3007"));
    }
}

#[cfg(test)]
mod additional_verifier_tests {
    use super::*;

    #[test]
    fn rejects_store_with_wrong_local_type() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "count".into(),
                    ty: Type::Int,
                    parameter_index: None,
                }],
                borrows: vec![],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::Literal {
                            result: 0,
                            value: LiteralValue::Bool(true),
                            ty: Type::Bool,
                        },
                        Instruction::StoreLocal {
                            local: LocalId(0),
                            value: 0,
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("bool cannot be stored in int local");
        assert!(errors.iter().any(|error| error.code == "HRT3017"));
    }

    #[test]
    fn rejects_call_with_incompatible_argument_type() {
        let callee = Function {
            name: "identity".into(),
            parameters: vec![Type::Int],
            returns: Type::Int,
            locals: vec![Local {
                id: LocalId(0),
                name: "value".into(),
                ty: Type::Int,
                parameter_index: Some(0),
            }],
            borrows: vec![],
            reference_bindings: vec![],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::LoadLocal {
                    result: 0,
                    local: LocalId(0),
                    ty: Type::Int,
                    access: LocalAccess::Copy,
                }],
                terminator: Terminator::Return(Some(0)),
            }],
            entry: BlockId(0),
        };
        let main_function = Function {
            name: "main".into(),
            parameters: vec![],
            returns: Type::Int,
            locals: vec![],
            borrows: vec![],
            reference_bindings: vec![],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![
                    Instruction::Literal {
                        result: 0,
                        value: LiteralValue::Bool(true),
                        ty: Type::Bool,
                    },
                    Instruction::Call {
                        result: Some(1),
                        function: "identity".into(),
                        arguments: vec![0],
                        returns: Type::Int,
                    },
                ],
                terminator: Terminator::Return(Some(1)),
            }],
            entry: BlockId(0),
        };
        let errors = verify_module(&Module {
            functions: vec![callee, main_function],
        })
        .expect_err("call argument type mismatch must fail");
        assert!(errors.iter().any(|error| error.code == "HRT3021"));
    }

    #[test]
    fn rejects_binary_result_type_mismatch() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::Bool,
                locals: vec![],
                borrows: vec![],
                reference_bindings: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::Literal {
                            result: 0,
                            value: LiteralValue::Int(1),
                            ty: Type::Int,
                        },
                        Instruction::Literal {
                            result: 1,
                            value: LiteralValue::Int(2),
                            ty: Type::Int,
                        },
                        Instruction::Binary {
                            result: 2,
                            op: BinaryOperator::Add,
                            ty: Type::Bool,
                            left: 0,
                            right: 1,
                        },
                    ],
                    terminator: Terminator::Return(Some(2)),
                }],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("binary result type must be int");
        assert!(errors.iter().any(|error| error.code == "HRT3018"));
    }
    #[test]
    fn verifies_create_reference_binds_the_created_loan_to_destination() {
        let loan = BorrowRecord {
            id: BorrowId(12),
            place: Place::local(LocalId(0)),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "make_view".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![
                    Local {
                        id: LocalId(0),
                        name: "owner".into(),
                        ty: Type::List(Box::new(Type::Int)),
                        parameter_index: Some(0),
                    },
                    Local {
                        id: LocalId(1),
                        name: "view".into(),
                        ty: Type::Borrow(Box::new(Type::List(Box::new(Type::Int)))),
                        parameter_index: None,
                    },
                ],
                borrows: vec![loan.clone()],
                reference_bindings: vec![ReferenceBinding {
                    local: LocalId(1),
                    borrow: loan.id,
                    kind: BorrowKind::Shared,
                }],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::CreateReference {
                            result: 0,
                            destination: LocalId(1),
                            borrow: loan.id,
                            place: loan.place.clone(),
                            kind: loan.kind,
                            region: loan.region,
                            parent: None,
                        },
                        Instruction::ReferenceRead {
                            result: 1,
                            local: LocalId(1),
                            borrow: loan.id,
                            kind: BorrowKind::Shared,
                            ty: Type::Borrow(Box::new(Type::List(Box::new(Type::Int)))),
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(verify_module(&module).is_ok());

        let mut erased_read = module.clone();
        erased_read.functions[0].blocks[0].instructions[1] = Instruction::LoadLocal {
            result: 1,
            local: LocalId(1),
            ty: Type::Borrow(Box::new(Type::List(Box::new(Type::Int)))),
            access: LocalAccess::Copy,
        };
        assert!(
            verify_module(&erased_read)
                .expect_err("reference provenance must not be erased by LoadLocal")
                .iter()
                .any(|diagnostic| diagnostic.code == "HRT3054")
        );
    }

    #[test]
    fn verifies_shared_reference_copy_preserves_loan_identity() {
        let loan = BorrowRecord {
            id: BorrowId(7),
            place: Place::local(LocalId(0)),
            kind: BorrowKind::Shared,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let module = Module {
            functions: vec![Function {
                name: "shared_copy".into(),
                parameters: vec![Type::List(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![
                    Local {
                        id: LocalId(0),
                        name: "owner".into(),
                        ty: Type::List(Box::new(Type::Int)),
                        parameter_index: Some(0),
                    },
                    Local {
                        id: LocalId(1),
                        name: "first".into(),
                        ty: Type::Borrow(Box::new(Type::List(Box::new(Type::Int)))),
                        parameter_index: None,
                    },
                    Local {
                        id: LocalId(2),
                        name: "second".into(),
                        ty: Type::Borrow(Box::new(Type::List(Box::new(Type::Int)))),
                        parameter_index: None,
                    },
                ],
                borrows: vec![loan.clone()],
                reference_bindings: vec![
                    ReferenceBinding {
                        local: LocalId(1),
                        borrow: loan.id,
                        kind: BorrowKind::Shared,
                    },
                    ReferenceBinding {
                        local: LocalId(2),
                        borrow: loan.id,
                        kind: BorrowKind::Shared,
                    },
                ],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: loan.id,
                            place: loan.place.clone(),
                            kind: loan.kind,
                            region: loan.region,
                            parent: None,
                        },
                        Instruction::StoreLocal {
                            local: LocalId(1),
                            value: 0,
                        },
                        Instruction::CopyReference {
                            source: LocalId(1),
                            destination: LocalId(2),
                            borrow: loan.id,
                        },
                        Instruction::EndBorrow { borrow: loan.id },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(verify_module(&module).is_ok());
    }

    #[test]
    fn verifies_mutable_reference_move_invalidates_source_binding() {
        let loan = BorrowRecord {
            id: BorrowId(9),
            place: Place::local(LocalId(0)),
            kind: BorrowKind::Mutable,
            region: BorrowRegion {
                start: BlockId(0),
                end: BlockId(0),
            },
            parent: None,
        };
        let mutable_ty = Type::MutableBorrow(Box::new(Type::Str));
        let module = Module {
            functions: vec![Function {
                name: "mutable_move".into(),
                parameters: vec![Type::Str],
                returns: Type::None,
                locals: vec![
                    Local {
                        id: LocalId(0),
                        name: "owner".into(),
                        ty: Type::Str,
                        parameter_index: Some(0),
                    },
                    Local {
                        id: LocalId(1),
                        name: "first".into(),
                        ty: mutable_ty.clone(),
                        parameter_index: None,
                    },
                    Local {
                        id: LocalId(2),
                        name: "second".into(),
                        ty: mutable_ty,
                        parameter_index: None,
                    },
                ],
                borrows: vec![loan.clone()],
                reference_bindings: vec![
                    ReferenceBinding {
                        local: LocalId(1),
                        borrow: loan.id,
                        kind: BorrowKind::Mutable,
                    },
                    ReferenceBinding {
                        local: LocalId(2),
                        borrow: loan.id,
                        kind: BorrowKind::Mutable,
                    },
                ],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: loan.id,
                            place: loan.place.clone(),
                            kind: loan.kind,
                            region: loan.region,
                            parent: None,
                        },
                        Instruction::StoreLocal {
                            local: LocalId(1),
                            value: 0,
                        },
                        Instruction::MoveReference {
                            source: LocalId(1),
                            destination: LocalId(2),
                            borrow: loan.id,
                        },
                        Instruction::ReferenceRead {
                            result: 1,
                            local: LocalId(1),
                            borrow: loan.id,
                            kind: BorrowKind::Mutable,
                            ty: Type::MutableBorrow(Box::new(Type::Str)),
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        // The moved-from reference must fail the dataflow check, even though
        // the static reference binding table still describes its destination.
        let errors = verify_module(&module).expect_err("mutable reference source was moved");
        assert!(errors.iter().any(|error| error.code == "HRT3049"));
    }

    #[test]
    fn accepts_borrowed_parameter_with_imported_loan_provenance() {
        let module = Module {
            functions: vec![Function {
                name: "inspect".into(),
                parameters: vec![Type::Borrow(Box::new(Type::Int))],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "value".into(),
                    ty: Type::Borrow(Box::new(Type::Int)),
                    parameter_index: Some(0),
                }],
                borrows: vec![BorrowRecord {
                    id: BorrowId(0),
                    place: Place {
                        local: LocalId(0),
                        projections: vec![Projection::Dereference],
                    },
                    kind: BorrowKind::Shared,
                    region: BorrowRegion {
                        start: BlockId(0),
                        end: BlockId(0),
                    },
                    parent: None,
                }],
                reference_bindings: vec![ReferenceBinding {
                    local: LocalId(0),
                    borrow: BorrowId(0),
                    kind: BorrowKind::Shared,
                }],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::BorrowLocal {
                            result: 0,
                            borrow: BorrowId(0),
                            place: Place {
                                local: LocalId(0),
                                projections: vec![Projection::Dereference],
                            },
                            kind: BorrowKind::Shared,
                            region: BorrowRegion {
                                start: BlockId(0),
                                end: BlockId(0),
                            },
                            parent: None,
                        },
                        Instruction::StoreLocal {
                            local: LocalId(0),
                            value: 0,
                        },
                        Instruction::DereferenceReference {
                            result: 1,
                            local: LocalId(0),
                            borrow: BorrowId(0),
                            kind: BorrowKind::Shared,
                            ty: Type::Int,
                        },
                        Instruction::EndBorrow {
                            borrow: BorrowId(0),
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        assert!(
            verify_module(&module).is_ok(),
            "borrowed parameter should import an external loan contract"
        );
    }
}

#[cfg(test)]
mod control_flow_verifier_tests {
    use super::*;

    fn module(blocks: Vec<BasicBlock>) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::None,
                locals: vec![],
                borrows: vec![],
                reference_bindings: vec![],
                blocks,
                entry: BlockId(0),
            }],
        }
    }

    #[test]
    fn rejects_duplicate_ssa_ids_across_blocks() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Int(1),
                    ty: Type::Int,
                }],
                terminator: Terminator::Jump(BlockId(1)),
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Int(2),
                    ty: Type::Int,
                }],
                terminator: Terminator::Return(None),
            },
        ]);
        let errors = verify_module(&module).expect_err("SSA identifiers are function-unique");
        assert!(errors.iter().any(|error| error.code == "HRT3024"));
    }

    #[test]
    fn rejects_branch_targets_that_do_not_exist() {
        let module = module(vec![BasicBlock {
            id: BlockId(0),
            instructions: vec![Instruction::Literal {
                result: 0,
                value: LiteralValue::Bool(true),
                ty: Type::Bool,
            }],
            terminator: Terminator::Jump(BlockId(99)),
        }]);
        let errors = verify_module(&module).expect_err("branch targets must exist");
        assert!(errors.iter().any(|error| error.code == "HRT3010"));
    }

    #[test]
    fn rejects_blocks_that_are_not_reachable_from_entry() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
        ]);
        let errors = verify_module(&module).expect_err("orphan blocks are invalid MIR");
        assert!(errors.iter().any(|error| error.code == "HRT3025"));
    }

    #[test]
    fn accepts_a_loop_back_edge_and_reachable_exit() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Bool(true),
                    ty: Type::Bool,
                }],
                terminator: Terminator::Branch {
                    condition: 0,
                    then_block: BlockId(1),
                    else_block: BlockId(2),
                },
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![],
                terminator: Terminator::Jump(BlockId(0)),
            },
            BasicBlock {
                id: BlockId(2),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
        ]);
        assert!(verify_module(&module).is_ok());
    }
}
