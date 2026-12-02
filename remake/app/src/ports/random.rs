use domain::rolls::Rolls;

/// The generator behind the domain's `Rolls` (docs/architecture.md section 4). It adds no method; the original LCG is in
/// `adapter-random` and each test implements both traits on its scripted fake.
pub trait RandomSource: Rolls {}
