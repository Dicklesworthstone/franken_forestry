## Appendix G. Glossary

### G.1 Forestry, timber and land

| Term | Meaning in this plan |
|---|---|
| AAC | Allowable annual cut: the provincial cap on harvest volume from a BC tenure or management unit |
| Adjacency / green-up | A rule that a harvest unit may not be cut until neighbouring openings have regrown to a stated height or age; makes scheduling combinatorial |
| ATFS / SFI / FSC | American Tree Farm System, Sustainable Forestry Initiative, Forest Stewardship Council: voluntary certification schemes; the system never asserts conformance |
| Basal area (BA) | Cross-sectional stem area at breast height per unit land area (ft²/ac or m²/ha) |
| BMP | Best management practice, typically state water-quality practices for forestry operations |
| BCTS | BC Timber Sales, the provincial agency that auctions Crown timber; its results anchor BC market pricing |
| Bucking / merchandising | Cutting a stem into logs by product (sawtimber, chip-n-saw, pulpwood, poles, peelers) to maximize value under specifications |
| Chip-n-saw (CNS) | Small sawtimber merchandised for chip-and-saw mills; a product class between pulpwood and sawtimber in the US South |
| Cruise | A field inventory of a tract or stand; an observation with its own error model |
| DBH | Diameter at breast height, 4.5 ft (1.37 m) |
| Delivered price / stumpage | Delivered: price at the mill gate; stumpage: price of standing timber, net of logging and haul |
| Depletion | The cost recovery of timber basis as timber is cut (US tax and book accounting) |
| Doyle / Scribner / International ¼ | Board-foot log rules; they disagree, often greatly for small logs; the system never prints unlabelled board feet |
| Even-aged / uneven-aged | Stands with one age cohort (plantations, clearcut regimes) versus several (selection systems) |
| Faustmann / LEV | The land expectation value: the present value of an infinite series of identical rotations on bare land; the classic optimal-rotation criterion |
| FIA / FIADB | USDA Forest Service Forest Inventory and Analysis program and its database of permanent, remeasured plots; public coordinates are fuzzed and swapped |
| FRPA / RESULTS | BC Forest and Range Practices Act; the provincial reporting system for silviculture obligations |
| FVS | Forest Vegetation Simulator: USFS individual-tree growth model with regional variants (SN, PN, WC, …); public domain; an Oracle here |
| Green ton / dry ton | Weight at harvest moisture versus oven-dry weight; the basis must be stated |
| HBU | Higher and better use: land worth more for a non-timber use (development, recreation, conservation) than for timber |
| HURDAT2 | NOAA's Atlantic hurricane best-track database |
| IDS | USFS Insect and Disease Survey (aerial detection), with survey-extent layers that define where absence is meaningful |
| LANDFIRE | US national landscape data (vegetation, fuels, disturbance); the 2025 release is used |
| LCMS / MTBS / CanLaD / NBAC | Landscape Change Monitoring System; Monitoring Trends in Burn Severity; Canadian Landscape Disturbance; National Burned Area Composite |
| Log rule / scale | The measurement of logs delivered to a mill; scale tickets resolve harvest forecasts |
| Lump-sum / pay-as-cut sale | Stumpage sold for a fixed price (buyer bears volume risk) versus per unit actually cut (seller bears it) |
| MBF / CCF / m³ / cord | Thousand board feet; hundred cubic feet; cubic metres; a stacked-wood volume of 128 ft³ |
| Pyrome | A fire-regime region used to aggregate fire statistics |
| QMD | Quadratic mean diameter |
| Rotation | Planting-to-final-harvest interval of an even-aged stand |
| SDI | Stand density index (Reineke); MaxDensity sets the self-thinning frontier |
| Site index | Height of dominant trees at a base age; a productivity measure |
| SMZ | Streamside management zone, where harvest is restricted to protect water |
| SSURGO / 3DEP | USDA soil survey geographic database; USGS 3D Elevation Program |
| TIMO / timber REIT / TRS | Timberland investment management organization; a real-estate investment trust holding timberland; its taxable REIT subsidiary |
| TPO | USFS Timber Product Output survey of mills; confidential at the mill level |
| TreeMap | USFS raster imputing FIA tree lists to 30 m pixels; used as a Transferred prior, not as truth |
| TTPT | Texas A&M Forest Service Timber Price Trends, bimonthly stumpage reports; the wedge's primary stumpage calibration anchor (C100) |
| LDAF | Louisiana Department of Agriculture and Forestry quarterly timber price reports; validation only |
| Wood basket | A mill's economically accessible timber supply area, by product, species, distance, terrain and competing buyers |

### G.2 System terms

| Term | Meaning |
|---|---|
| Claim | The universal typed value: every number with its support and provenance (§7.4) |
| Evidence class | How a number is known, ranked by the NL-2 order; agent output is always an Assertion (§7.4) |
| Knowledge state | Whether a value is known or estimated, or the non-value state renderers show instead (§7.4) |
| Measurand family | World (what is), Contract (what a rule computes), Counterfactual (what would have been; sealed worlds only) (§7) |
| Absence class A0–A4 | §7.4 survey, sensitivity and extractability classes; only A2 supports a decaying negative |
| UU | Unknown-unknown term: a mandatory widening for beyond-record tails and model-form gaps (§7) |
| Landbase | The sealed, coordinate-free compiled artifact describing land: cells, stands, parcels, coverage, terrain, network (§13) |
| BeliefSpec / realization | The hash-addressed definition of a forest belief; tree-list particles carrying a growth-family identity (§14) |
| Growth family / member | A set of differently-specified growth models (FVS-lifted, FIA-fitted, process-modified) with validity boxes (§14) |
| PlanCertificate | Machine-checkable evidence that a harvest schedule satisfies its constraints and bounds (§16) |
| DecisionCard | One-screen comparison of feasible contingent options with value, risk and what would change the ranking (§26) |
| PlanOfRecord | A ratified, digest-addressed plan with tolerances and contingencies; lines are released by conformance (§28) |
| PolicyArtifact | A hashed, frozen, contingent policy executed by the gym's interpreter (§27) |
| ConfirmationRequest / receipt | A submission of a policy for scoring against a baseline slate across a misspecification family; its sealed verdict (§27) |
| Misspecification family | The declared set of differently-wrong truth conditions a policy must win across (§27) |
| CRN | Common random numbers: pairing candidate and baselines on identical draws to cancel noise |
| α-spending | Allocating total false-promotion probability across repeated submissions (α_i = α/[i(i+1)]) |
| e-process | An anytime-valid evidence process for sequential monitoring |
| WorldKind | Sim, Replay, Shadow, Real: the four worlds sharing one protocol (§28) |
| Mandate | An attenuable, expiring grant of authority for an action class with ceilings (§28) |
| Signature act | An action that always needs a per-effect human signature (land sale, acquisition, carbon registration) (§28) |
| Sealer | `fforest-sealer`, the separate-user process holding sealed truth, seeds and scorer secrets (§35.3) |
| KernelCtl | The control block a kernel receives instead of a runtime context: seed, time, budget, cancel probe (§30) |
| Posture | How a dependency is used: Consume, Lift, Data, Worker, Oracle, Pattern (§30) |
| Envelope | The JSON response shape of every verb, with constant no-claim flags (§29.6) |
| Wedge | `Analog-SabinePine-01` (§5.2) |

ID families follow spine §S3.
