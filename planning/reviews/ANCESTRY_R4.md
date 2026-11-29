# Semantic ancestry check (planning/beads/check_ancestry.py)

Beads: 503. Names with one owning bead: 167; with several: 8. **Candidate missing edges: 198**, on 59 beads.

## Candidate missing edges (user → owner)

| Bead | Needs | Owner | Owner's title |
|---|---|---|---|
| BD-013 | `FFOREST-REF-515` | BD-011 | §30.6 P-2 one asupersync package id per closure (`xtask check-runtime-ids`, FFOREST-REF-51 |
| BD-027 | `GATE-LIFT-01` | BD-446 | GATE-LIFT-01 run and record (named interface bead for the M0 lifts) |
| BD-030 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-032 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-032 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-032 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-033 | `CardForm` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-033 | `ConversionCard` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-033 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-033 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-033 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-033 | `MeasurandId` | BD-034 | §8.4 `MeasurandId`, method and rule editions, and `MeasurandMapping` between editions |
| BD-033 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-033 | `ValidityBox` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-034 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-034 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-034 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-034 | `FxClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-034 | `MoneyBasis` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-034 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-034 | `RateClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-034 | `RoundingRule` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-035 | `CardForm` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-035 | `ConversionCard` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-035 | `DecayLaw` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-035 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-035 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-035 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-035 | `FxClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-035 | `MoneyBasis` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-035 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-035 | `RateClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-035 | `RoundingRule` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-035 | `ValidityBox` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-036 | `FFOREST-REF-109` | BD-049 | §8.4 `map(claim, card)`; G-UNIT-3 (FFOREST-REF-109, 210) and NL-13 |
| BD-037 | `FMT-ANCHOR-1` | BD-064 | §12.4 FMT-ANCHOR-1 anchors and rebuildable projections (INV-LEDGER-3) |
| BD-037 | `GrowthCalendar` | BD-038 | §8.5 `SiteCalendar`, `GrowthCalendar` and `ReportingCalendar`; G-TIME-1 (FFOREST-REF-118) |
| BD-037 | `ReportingCalendar` | BD-038 | §8.5 `SiteCalendar`, `GrowthCalendar` and `ReportingCalendar`; G-TIME-1 (FFOREST-REF-118) |
| BD-037 | `SiteCalendar` | BD-038 | §8.5 `SiteCalendar`, `GrowthCalendar` and `ReportingCalendar`; G-TIME-1 (FFOREST-REF-118) |
| BD-038 | `TemporalStamp` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-038 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-039 | `BoardFeet` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-039 | `CardForm` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-039 | `ConversionCard` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-039 | `DecayLaw` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-039 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-039 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-039 | `LogRule` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-039 | `MeasurandId` | BD-034 | §8.4 `MeasurandId`, method and rule editions, and `MeasurandMapping` between editions |
| BD-039 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-039 | `ValidityBox` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-040 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-041 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-041 | `FMT-CERT-1` | BD-066 | §12.4 FMT-CERT-1 certificates and determinism classes (ADR-DET-01, INV-DET-2) |
| BD-041 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-042 | `BoardFeet` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-042 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-042 | `FxClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-042 | `LogRule` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-042 | `MoneyBasis` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-042 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-042 | `RateClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-042 | `RoundingRule` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-045 | `AbsenceClass` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-045 | `MeasurandFamily` | BD-046 | §7.4 `MeasurandFamily` (World, Contract, Counterfactual); NL-9, INV-CLAIM-4 and G-MEAS (FF |
| BD-045 | `UuTerm` | BD-048 | §7.4 `UuTerm` forms and the reference-class registry; INV-CLAIM-2 and G-UU |
| BD-046 | `AbsenceClass` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-046 | `CalibrationFlag` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-046 | `KnowledgeState` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-046 | `UuTerm` | BD-048 | §7.4 `UuTerm` forms and the reference-class registry; INV-CLAIM-2 and G-UU |
| BD-047 | `CalibrationFlag` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-047 | `KnowledgeState` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-047 | `MeasurandFamily` | BD-046 | §7.4 `MeasurandFamily` (World, Contract, Counterfactual); NL-9, INV-CLAIM-4 and G-MEAS (FF |
| BD-047 | `UuTerm` | BD-048 | §7.4 `UuTerm` forms and the reference-class registry; INV-CLAIM-2 and G-UU |
| BD-048 | `AbsenceClass` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-048 | `CalibrationFlag` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-048 | `KnowledgeState` | BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) |
| BD-048 | `MeasurandFamily` | BD-046 | §7.4 `MeasurandFamily` (World, Contract, Counterfactual); NL-9, INV-CLAIM-4 and G-MEAS (FF |
| BD-049 | `BoardFeet` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-049 | `DecayLaw` | BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) |
| BD-049 | `FxClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-049 | `LogRule` | BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-R |
| BD-049 | `MoneyBasis` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-049 | `RateClaim` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-049 | `RoundingRule` | BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-RE |
| BD-060 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-060 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-060 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-061 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-061 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-061 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-064 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-064 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-064 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-066 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-066 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-066 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-068 | `DocRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-068 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-068 | `VintageRef` | BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes |
| BD-098 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-098 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-098 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-099 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-099 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-099 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-101 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-101 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-101 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-102 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-102 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-102 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-103 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-103 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-103 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-104 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-104 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-104 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-105 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-105 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-105 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-107 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-107 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-107 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-108 | `FMT-ENV-1` | BD-303 | §29.6 FMT-ENV-1 envelope with constant flags and claim-only data |
| BD-114 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-114 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-114 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-115 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-115 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-115 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-116 | `FFOREST-REF-225` | BD-282 | §10.8 INV-FCST-6 witness check for gate eligibility; FFOREST-REF-225 |
| BD-126 | `HarvestUnit` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-126 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-126 | `NetworkEdge` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-126 | `OpeningRecord` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-127 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-127 | `NetworkEdge` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-127 | `StandSite` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-127 | `UnitTerrain` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-128 | `HarvestUnit` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-128 | `OpeningRecord` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-128 | `StandSite` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-128 | `UnitTerrain` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-135 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-135 | `HarvestUnit` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-135 | `LandbaseView` | BD-132 | §13.4 kernel read API `LandbaseView` and reference-consumer conformance |
| BD-135 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-135 | `NetworkEdge` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-135 | `OpeningRecord` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-135 | `StandSite` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-135 | `UnitTerrain` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-136 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-136 | `HarvestUnit` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-136 | `LandbaseView` | BD-132 | §13.4 kernel read API `LandbaseView` and reference-consumer conformance |
| BD-136 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-136 | `NetworkEdge` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-136 | `OpeningRecord` | BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; |
| BD-136 | `StandSite` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-136 | `UnitTerrain` | BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain |
| BD-161 | `RegimeContrast` | BD-163 | §14.4 ADR-GROW-04 `RegimeContrast` certification; G-LINEAGE, G-HCAL, G-VBOX; §27 detectors |
| BD-170 | `RealizationSetId` | BD-159 | §14.4 inventory types: `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `Evidence`; FMT-BE |
| BD-170 | `RegimeContrast` | BD-163 | §14.4 ADR-GROW-04 `RegimeContrast` certification; G-LINEAGE, G-HCAL, G-VBOX; §27 detectors |
| BD-171 | `RealizationSetId` | BD-159 | §14.4 inventory types: `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `Evidence`; FMT-BE |
| BD-172 | `RegimeContrast` | BD-163 | §14.4 ADR-GROW-04 `RegimeContrast` certification; G-LINEAGE, G-HCAL, G-VBOX; §27 detectors |
| BD-179 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-179 | `ExactQty` | BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST |
| BD-179 | `FFOREST-REF-258` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-179 | `ForestTime` | BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-0 |
| BD-179 | `KernelCtl` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-179 | `MoistureBasis` | BD-032 | §8.4 `Qty<D,B,R>`, `MassBasis`, `MoistureBasis`, `SgBasis` and `VolumeKind`; G-UNIT-1 (FFO |
| BD-179 | `PhiloxKey` | BD-041 | §30.8 `KernelCtl`, `PhiloxKey`, `WorkBudget`, `CancelProbe` and §12.4 determinism classes |
| BD-179 | `RealizationSetId` | BD-159 | §14.4 inventory types: `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `Evidence`; FMT-BE |
| BD-179 | `RegimeContrast` | BD-163 | §14.4 ADR-GROW-04 `RegimeContrast` certification; G-LINEAGE, G-HCAL, G-VBOX; §27 detectors |
| BD-180 | `RealizationSetId` | BD-159 | §14.4 inventory types: `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `Evidence`; FMT-BE |
| BD-196 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-196 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-198 | `MarketAttach` | BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) |
| BD-198 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-222 | `VoiEstimate` | BD-221 | §14.7 `VoiEstimate` engine and its §26.11 DecisionCard front end, and bitemporal replay |
| BD-273 | `ForecastRecord` | BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFORE |
| BD-273 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-274 | `ForecastRecord` | BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFORE |
| BD-274 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-275 | `ForecastRecord` | BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFORE |
| BD-275 | `InvestigationCase` | BD-276 | §10.6 `InvestigationCase` automaton with raw and corrected segments |
| BD-275 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-276 | `ForecastRecord` | BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFORE |
| BD-276 | `OutcomeVintageRule` | BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeV |
| BD-276 | `SequentialPit` | BD-275 | §10.6 `SequentialPit` monitor over resolution order (HYPOTHESIS) |
| BD-277 | `InvestigationCase` | BD-276 | §10.6 `InvestigationCase` automaton with raw and corrected segments |
| BD-277 | `SequentialPit` | BD-275 | §10.6 `SequentialPit` monitor over resolution order (HYPOTHESIS) |
| BD-285 | `InvestigationCase` | BD-276 | §10.6 `InvestigationCase` automaton with raw and corrected segments |
| BD-285 | `SequentialPit` | BD-275 | §10.6 `SequentialPit` monitor over resolution order (HYPOTHESIS) |
| BD-335 | `GATE-CARD-01a` | BD-453 | GATE-CARD-01a run and record (M0) |
| BD-444 | `GATE-LIFT-01` | BD-446 | GATE-LIFT-01 run and record (named interface bead for the M0 lifts) |
| BD-464 | `EvidenceClass` | BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` |
| BD-464 | `FMT-CAS-1` | BD-061 | §12.4 FMT-CAS-1 content-addressed store (4 MiB chunks, fanout-16 Merkle, root last) |

## Names introduced by more than one title (name one owner)

| Name | Beads |
|---|---|
| `BeliefSpec` | BD-159, BD-334 |
| `EvidenceCut` | BD-159, BD-334 |
| `FFOREST-REF-531` | BD-449, BD-450 |
| `FMT-CORPUS-1` | BD-090, BD-107 |
| `FMT-DIALECT-1` | BD-097, BD-487 |
| `FMT-POLICY-1` | BD-230, BD-339 |
| `FMT-SNAP-1` | BD-037, BD-281 |
| `RouteClaim` | BD-128, BD-193 |
