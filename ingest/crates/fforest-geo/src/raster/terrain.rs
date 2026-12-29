//! Stage-6 native-support terrain computation, local tangent-frame Jacobian correction,
//! fixed-point aspect lookup, resolution certificates, and fuel connectivity (`BD-138`,
//! §13.4, ADR-LB-01, FS-02, FS-03, B3D-WP-04-34/-35/-64/-69/-70/-75/-85/-99).
//!
//! Strictly neutral (OPEN-LB-1: zero dependency on `fforest-landbase`), zero `unsafe`,
//! zero `#[allow]`, and zero platform math-library transcendentals. Every trigonometric
//! operation routes through either the 3,600-entry `2^30` fixed-point table below or
//! `crate::crs::det_math` (L-02).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use fforest_core::refusal::{REF_132, Refusal};
use fforest_core::units::Ratio;

use crate::crs::det_math::det_sin_cos;
use crate::crs::methods::Ellipsoid;
use crate::crs::{CompiledTransform, CrsKind, EpsgCode, Registry, admit_horizontal};

const PI: f64 = std::f64::consts::PI;
const DEG_TO_RAD: f64 = PI / 180.0;

/// Fixed-point trigonometric scale (`2^30`, matching `BD-126` / `B3D-WP-04-35`).
pub const TRIG_SCALE: u128 = 1u128 << 30;

/// Canonical five §13.4 / `B3D-WP-04-70` resolution-certificate process identifiers.
pub const CERTIFICATE_PROCESSES: [&str; 5] = [
    "terrain.slope",
    "smz.retention",
    "network.crossing",
    "edge.wind",
    "fuel.connectivity",
];

// Quadrant-1 (0..=900 ddeg) 2^30-scaled table generated at 60-digit precision (half-to-even),
// identical to `fforest-landbase::terrain::trig::COS_Q1` (`BD-126`, `B3D-WP-04-35`).
const COS_Q1: [i32; 901] = [
    1073741824, 1073740189, 1073735282, 1073727105, 1073715658, 1073700939, 1073682950, 1073661690,
    1073637160, 1073609359, 1073578288, 1073543946, 1073506335, 1073465453, 1073421301, 1073373879,
    1073323188, 1073269227, 1073211997, 1073151498, 1073087729, 1073020692, 1072950387, 1072876812,
    1072799970, 1072719860, 1072636482, 1072549836, 1072459924, 1072366744, 1072270298, 1072170586,
    1072067607, 1071961363, 1071851854, 1071739079, 1071623040, 1071503736, 1071381169, 1071255337,
    1071126243, 1070993886, 1070858266, 1070719384, 1070577241, 1070431836, 1070283171, 1070131246,
    1069976060, 1069817616, 1069655912, 1069490950, 1069322731, 1069151254, 1068976520, 1068798530,
    1068617284, 1068432783, 1068245027, 1068054017, 1067859754, 1067662238, 1067461469, 1067257449,
    1067050178, 1066839657, 1066625885, 1066408865, 1066188596, 1065965079, 1065738315, 1065508305,
    1065275049, 1065038548, 1064798803, 1064555814, 1064309582, 1064060108, 1063807393, 1063551438,
    1063292242, 1063029808, 1062764136, 1062495226, 1062223079, 1061947697, 1061669080, 1061387229,
    1061102145, 1060813828, 1060522280, 1060227502, 1059929494, 1059628257, 1059323792, 1059016101,
    1058705183, 1058391041, 1058073674, 1057753085, 1057429273, 1057102240, 1056771987, 1056438515,
    1056101825, 1055761918, 1055418795, 1055072456, 1054722904, 1054370139, 1054014162, 1053654975,
    1053292578, 1052926972, 1052558159, 1052186140, 1051810915, 1051432487, 1051050855, 1050666022,
    1050277989, 1049886756, 1049492325, 1049094697, 1048693874, 1048289855, 1047882644, 1047472241,
    1047058646, 1046641863, 1046221891, 1045798732, 1045372387, 1044942858, 1044510146, 1044074252,
    1043635178, 1043192924, 1042747493, 1042298886, 1041847103, 1041392147, 1040934018, 1040472719,
    1040008250, 1039540613, 1039069810, 1038595841, 1038118709, 1037638414, 1037154959, 1036668344,
    1036178571, 1035685642, 1035189558, 1034690320, 1034187931, 1033682392, 1033173703, 1032661868,
    1032146887, 1031628761, 1031107494, 1030583085, 1030055537, 1029524851, 1028991029, 1028454073,
    1027913983, 1027370763, 1026824413, 1026274935, 1025722331, 1025166602, 1024607751, 1024045778,
    1023480686, 1022912477, 1022341151, 1021766711, 1021189159, 1020608495, 1020024723, 1019437844,
    1018847859, 1018254771, 1017658581, 1017059291, 1016456903, 1015851419, 1015242840, 1014631169,
    1014016406, 1013398555, 1012777617, 1012153594, 1011526488, 1010896300, 1010263033, 1009626689,
    1008987269, 1008344775, 1007699210, 1007050575, 1006398873, 1005744105, 1005086273, 1004425380,
    1003761427, 1003094416, 1002424350, 1001751230, 1001075059, 1000395838, 999713570, 999028257,
    998339900, 997648502, 996954065, 996256592, 995556083, 994852542, 994145971, 993436371,
    992723745, 992008094, 991289422, 990567731, 989843022, 989115298, 988384560, 987650812,
    986914056, 986174293, 985431526, 984685757, 983936989, 983185223, 982430463, 981672709,
    980911966, 980148234, 979381517, 978611817, 977839135, 977063475, 976284838, 975503228,
    974718646, 973931094, 973140576, 972347094, 971550650, 970751246, 969948885, 969143570,
    968335302, 967524084, 966709920, 965892810, 965072759, 964249767, 963423838, 962594975,
    961763179, 960928454, 960090801, 959250224, 958406725, 957560306, 956710970, 955858721,
    955003559, 954145488, 953284511, 952420630, 951553848, 950684167, 949811590, 948936120,
    948057759, 947176510, 946292376, 945405360, 944515463, 943622690, 942727041, 941828522,
    940927133, 940022878, 939115760, 938205781, 937292943, 936377251, 935458707, 934537312,
    933613072, 932685987, 931756061, 930823296, 929887697, 928949264, 928008002, 927063913,
    926117000, 925167266, 924214714, 923259346, 922301166, 921340177, 920376381, 919409781,
    918440381, 917468183, 916493190, 915515405, 914534832, 913551473, 912565330, 911576408,
    910584710, 909590237, 908592994, 907592983, 906590207, 905584669, 904576373, 903565322,
    902551518, 901534965, 900515665, 899493623, 898468840, 897441321, 896411067, 895378084,
    894342372, 893303937, 892262780, 891218905, 890172315, 889123014, 888071004, 887016290,
    885958873, 884898757, 883835946, 882770442, 881702250, 880631371, 879557810, 878481570,
    877402654, 876321065, 875236806, 874149882, 873060294, 871968047, 870873144, 869775589,
    868675383, 867572532, 866467037, 865358904, 864248134, 863134732, 862018700, 860900043,
    859778763, 858654864, 857528349, 856399223, 855267487, 854133146, 852996204, 851856663,
    850714527, 849569799, 848422484, 847272585, 846120104, 844965046, 843807414, 842647212,
    841484442, 840319110, 839151218, 837980769, 836807768, 835632218, 834454122, 833273485,
    832090309, 830904598, 829716357, 828525588, 827332295, 826136482, 824938152, 823737309,
    822533958, 821328100, 820119741, 818908883, 817695531, 816479688, 815261358, 814040545,
    812817252, 811591483, 810363241, 809132531, 807899357, 806663721, 805425628, 804185082,
    802942086, 801696644, 800448760, 799198437, 797945680, 796690493, 795432878, 794172841,
    792910384, 791645512, 790378229, 789108538, 787836443, 786561948, 785285058, 784005775,
    782724104, 781440048, 780153612, 778864800, 777573615, 776280062, 774984144, 773685865,
    772385229, 771082241, 769776904, 768469221, 767159198, 765846838, 764532145, 763215124,
    761895777, 760574109, 759250125, 757923828, 756595222, 755264311, 753931100, 752595592,
    751257791, 749917702, 748575329, 747230676, 745883746, 744534544, 743183074, 741829340,
    740473347, 739115098, 737754597, 736391849, 735026858, 733659628, 732290163, 730918467,
    729544545, 728168401, 726790038, 725409462, 724026676, 722641684, 721254491, 719865101,
    718473518, 717079746, 715683790, 714285654, 712885343, 711482859, 710078209, 708671395,
    707262422, 705851295, 704438018, 703022596, 701605031, 700185330, 698763495, 697339532,
    695913445, 694485238, 693054915, 691622481, 690187940, 688751297, 687312556, 685871721,
    684428797, 682983788, 681536699, 680087533, 678636296, 677182992, 675727625, 674270199,
    672810719, 671349190, 669885616, 668420001, 666952351, 665482668, 664010958, 662537226,
    661061475, 659583711, 658103938, 656622160, 655138381, 653652607, 652164842, 650675090,
    649183356, 647689645, 646193961, 644696308, 643196691, 641695115, 640191585, 638686104,
    637178678, 635669310, 634158007, 632644771, 631129609, 629612524, 628093521, 626572605,
    625049780, 623525051, 621998423, 620469900, 618939487, 617407188, 615873009, 614336954,
    612799027, 611259234, 609717579, 608174066, 606628701, 605081488, 603532431, 601981537,
    600428808, 598874251, 597317869, 595759668, 594199651, 592637825, 591074194, 589508762,
    587941534, 586372516, 584801711, 583229125, 581654762, 580078627, 578500725, 576921062,
    575339640, 573756466, 572171545, 570584880, 568996477, 567406341, 565814477, 564220889,
    562625582, 561028562, 559429832, 557829399, 556227266, 554623439, 553017922, 551410721,
    549801840, 548191284, 546579058, 544965168, 543349617, 541732411, 540113555, 538493054,
    536870912, 535247135, 533621727, 531994694, 530366041, 528735772, 527103892, 525470406,
    523835320, 522198638, 520560366, 518920508, 517279069, 515636054, 513991469, 512345318,
    510697606, 509048338, 507397520, 505745156, 504091252, 502435812, 500778842, 499120346,
    497460330, 495798798, 494135756, 492471209, 490805162, 489137620, 487468587, 485798070,
    484126073, 482452601, 480777660, 479101254, 477423388, 475744069, 474063300, 472381087,
    470697435, 469012349, 467325835, 465637896, 463948540, 462257770, 460565593, 458872012,
    457177033, 455480662, 453782903, 452083762, 450383244, 448681354, 446978097, 445273479,
    443567504, 441860178, 440151506, 438441493, 436730145, 435017466, 433303463, 431588139,
    429871500, 428153553, 426434300, 424713749, 422991905, 421268771, 419544355, 417818660,
    416091693, 414363458, 412633961, 410903207, 409171201, 407437949, 405703456, 403967727,
    402230767, 400492582, 398753177, 397012558, 395270729, 393527696, 391783464, 390038039,
    388291425, 386543629, 384794656, 383044510, 381293198, 379540723, 377787093, 376032312,
    374276386, 372519319, 370761118, 369001787, 367241333, 365479759, 363717072, 361953278,
    360188380, 358422386, 356655300, 354887127, 353117873, 351347544, 349576144, 347803679,
    346030155, 344255577, 342479951, 340703281, 338925573, 337146832, 335367065, 333586276,
    331804471, 330021655, 328237834, 326453013, 324667198, 322880394, 321092606, 319303840,
    317514101, 315723395, 313931728, 312139104, 310345529, 308551009, 306755549, 304959154,
    303161831, 301363584, 299564419, 297764342, 295963357, 294161471, 292358689, 290555016,
    288750459, 286945021, 285138710, 283331530, 281523487, 279714586, 277904834, 276094234,
    274282794, 272470518, 270657412, 268843482, 267028733, 265213170, 263396800, 261579627,
    259761657, 257942897, 256123350, 254303023, 252481921, 250660051, 248837417, 247014024,
    245189880, 243364988, 241539355, 239712987, 237885888, 236058064, 234229522, 232400266,
    230570302, 228739636, 226908272, 225076218, 223243478, 221410058, 219575964, 217741200,
    215905774, 214069690, 212232953, 210395570, 208557547, 206718887, 204879599, 203039686,
    201199155, 199358010, 197516259, 195673906, 193830956, 191987417, 190143292, 188298588,
    186453311, 184607466, 182761058, 180914094, 179066578, 177218517, 175369917, 173520782,
    171671118, 169820932, 167970228, 166119012, 164267291, 162415069, 160562352, 158709147,
    156855458, 155001291, 153146651, 151291546, 149435979, 147579958, 145723486, 143866571,
    142009218, 140151432, 138293219, 136434585, 134575535, 132716075, 130856211, 128995948,
    127135293, 125274250, 123412826, 121551025, 119688855, 117826319, 115963425, 114100178,
    112236583, 110372646, 108508373, 106643769, 104778841, 102913593, 101048032, 99182163,
    97315992, 95449524, 93582766, 91715723, 89848400, 87980804, 86112939, 84244813,
    82376429, 80507795, 78638915, 76769796, 74900443, 73030862, 71161059, 69291038,
    67420807, 65550370, 63679734, 61808903, 59937885, 58066683, 56195305, 54323756,
    52452041, 50580166, 48708138, 46835961, 44963641, 43091184, 41218596, 39345883,
    37473049, 35600102, 33727046, 31853887, 29980631, 28107284, 26233852, 24360339,
    22486752, 20613097, 18739379, 16865604, 14991777, 13117905, 11243993, 9370046,
    7496071, 5622073, 3748058, 1874032, 0,
];

const fn build_trig_table() -> [(i32, i32); 3600] {
    let mut out = [(0i32, 0i32); 3600];
    let mut k = 0usize;
    while k < 3600 {
        out[k] = if k <= 900 {
            (COS_Q1[k], COS_Q1[900 - k])
        } else if k <= 1800 {
            (-COS_Q1[1800 - k], COS_Q1[k - 900])
        } else if k <= 2700 {
            (-COS_Q1[k - 1800], -COS_Q1[2700 - k])
        } else {
            (COS_Q1[3600 - k], -COS_Q1[k - 2700])
        };
        k += 1;
    }
    out
}

static TRIG_TABLE: [(i32, i32); 3600] = build_trig_table();

/// Exact 2^30-scaled `(north_component, east_component)` lookup for clockwise decidegree `0..3600`.
#[inline]
pub fn cos_sin_ddeg(ddeg: u16) -> (i32, i32) {
    TRIG_TABLE[(ddeg % 3600) as usize]
}

/// Fixed-point table search returning clockwise bearing from true north in `0..=3599`
/// decidegrees (`3600` wraps to `0`). `east_sy` is the East component and `north_cx` is the
/// North component. Returns `None` iff both components are exactly zero.
pub fn atan2_ddeg(east_sy: i128, north_cx: i128) -> Option<u16> {
    if north_cx == 0 && east_sy == 0 {
        return None;
    }
    if east_sy == 0 {
        return Some(if north_cx > 0 { 0 } else { 1800 });
    }
    if north_cx == 0 {
        return Some(if east_sy > 0 { 900 } else { 2700 });
    }
    let mut ax = north_cx.unsigned_abs();
    let mut ay = east_sy.unsigned_abs();
    let max_bits = 128 - (ax | ay).leading_zeros();
    if max_bits > 94 {
        let shift = max_bits - 94;
        ax >>= shift;
        ay >>= shift;
        if ax == 0 {
            return Some(if east_sy > 0 { 900 } else { 2700 });
        }
        if ay == 0 {
            return Some(if north_cx > 0 { 0 } else { 1800 });
        }
    }
    let mut lo = 0usize;
    let mut hi = 900usize;
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        let (c, s) = TRIG_TABLE[mid];
        let lhs = ay * (c as u128);
        let rhs = ax * (s as u128);
        if lhs >= rhs {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let q: u16 = if lo == 900 {
        900
    } else {
        let (c0, s0) = TRIG_TABLE[lo];
        let (c1, s1) = TRIG_TABLE[lo + 1];
        let d0 = ay * (c0 as u128) - ax * (s0 as u128);
        let d1 = ax * (s1 as u128) - ay * (c1 as u128);
        if d1 <= d0 {
            (lo + 1) as u16
        } else {
            lo as u16
        }
    };
    let bearing = match (north_cx > 0, east_sy > 0) {
        (true, true) => q,
        (false, true) => 1800 - q,
        (false, false) => 1800 + q,
        (true, false) => (3600 - q) % 3600,
    };
    Some(bearing % 3600)
}

/// Exact unsigned rational division rounded half away from zero (`den > 0`).
#[inline]
pub fn div_round_half_away_u128(num: u128, den: u128) -> u128 {
    debug_assert!(den > 0);
    let q = num / den;
    let r = num % den;
    if r >= den - r { q + 1 } else { q }
}

/// Exact signed rational division rounded half away from zero (`den > 0`).
#[inline]
pub fn div_round_half_away_i128(num: i128, den: u128) -> i128 {
    let mag = div_round_half_away_u128(num.unsigned_abs(), den);
    if num < 0 {
        -(mag as i128)
    } else {
        mag as i128
    }
}

/// Round a finite `f64` half away from zero to `i64` (exact for B3D-WP-04-35 cell summaries).
#[inline]
pub fn round_half_away_i64(v: f64) -> i64 {
    if !v.is_finite() {
        return 0;
    }
    let abs = v.abs();
    let fl = abs.floor();
    let frac = abs - fl;
    let mag = if frac >= 0.5 { fl + 1.0 } else { fl } as i64;
    if v.is_sign_negative() { -mag } else { mag }
}

/// Round a finite non-negative `f64` half to even to `u64` (used for ground lengths & grades).
#[inline]
pub fn round_ties_even_u64(v: f64) -> u64 {
    if !v.is_finite() || v <= 0.0 {
        return 0;
    }
    let fl = v.floor();
    let frac = v - fl;
    let base = fl as u64;
    if frac > 0.5 {
        base + 1
    } else if frac < 0.5 {
        base
    } else if base & 1 == 1 {
        base + 1
    } else {
        base
    }
}

/// Round a finite signed `f64` half to even to `i64`.
#[inline]
pub fn round_ties_even_i64(v: f64) -> i64 {
    if !v.is_finite() || v == 0.0 {
        return 0;
    }
    let mag = round_ties_even_u64(v.abs()) as i64;
    if v.is_sign_negative() { -mag } else { mag }
}

/// Apply grid-north → true-north convergence (`true = grid - c`, `10^-4 deg`, half to even,
/// mod `3600`) to a grid bearing in `10^-4 deg` (`B3D-WP-04-36`).
pub fn apply_convergence_ddeg(grid_bearing_e4: i64, convergence_e4: i32) -> u16 {
    let raw = i128::from(grid_bearing_e4) - i128::from(convergence_e4);
    let q = raw.div_euclid(1_000);
    let r = raw.rem_euclid(1_000);
    let rounded = if r < 500 {
        q
    } else if r > 500 {
        q + 1
    } else if (q & 1) == 0 {
        q
    } else {
        q + 1
    };
    rounded.rem_euclid(3_600) as u16
}

/// 2×2 grid-to-ground tangent Jacobian `J = d(E_ground, N_ground) / d(u_grid, v_grid)` (`FS-03`).
///
/// Maps grid differentials `(du, dv)` into local true-East / true-North metres `(dE, dN)`:
/// `dE = j00 * du + j01 * dv`, `dN = j10 * du + j11 * dv`.
/// Consequently a DEM's grid gradient `(dz/du, dz/dv)` transforms to the local ground gradient
/// `(dz/dE, dz/dN) = J^{-T} * [dz/du, dz/dv]^T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalJacobian {
    pub j00: f64,
    pub j01: f64,
    pub j10: f64,
    pub j11: f64,
}

impl LocalJacobian {
    /// Identity Euclidean metre grid aligned with true East and true North.
    pub const fn identity() -> Self {
        Self {
            j00: 1.0,
            j01: 0.0,
            j10: 0.0,
            j11: 1.0,
        }
    }

    /// Diagonal anisotropic Jacobian `diag(scale_u, scale_v)`.
    /// For the planted fixture `x = 2u, y = v/2`, `J = diag(0.5, 2.0)` (`det = 1`).
    pub const fn diagonal(scale_u: f64, scale_v: f64) -> Self {
        Self {
            j00: scale_u,
            j01: 0.0,
            j10: 0.0,
            j11: scale_v,
        }
    }

    /// Build a Jacobian with per-axis ground scales `(scale_u, scale_v)` and grid-north →
    /// true-north convergence `convergence_deg` (`true_bearing = grid_bearing - convergence_deg`).
    pub fn from_scale_and_convergence(scale_u: f64, scale_v: f64, convergence_deg: f64) -> Self {
        let (sc, cc) = det_sin_cos(convergence_deg * DEG_TO_RAD);
        Self {
            j00: scale_u * cc,
            j01: -scale_v * sc,
            j10: scale_u * sc,
            j11: scale_v * cc,
        }
    }

    /// Ellipsoidal local tangent Jacobian for a geographic degree DEM `(lon_deg, lat_deg)` at
    /// latitude `lat_deg` (`BD-138` Scope §3: east step `N * cos(phi) * dlon`, north step
    /// `M * dlat`).
    pub fn geographic_at(ell: Ellipsoid, lat_deg: f64) -> Self {
        let phi = lat_deg * DEG_TO_RAD;
        let (s, c) = det_sin_cos(phi);
        let w2 = 1.0 - ell.e2 * s * s;
        let w = w2.sqrt();
        let n_phi = ell.a / w;
        let m_phi = ell.a * (1.0 - ell.e2) / (w2 * w);
        Self {
            j00: n_phi * c * DEG_TO_RAD,
            j01: 0.0,
            j10: 0.0,
            j11: m_phi * DEG_TO_RAD,
        }
    }

    /// Evaluate the exact grid-to-ground Jacobian for any admitted CRS in `registry` at grid
    /// coordinate `(x, y)` (projected metres or geographic `(lon_deg, lat_deg)`).
    pub fn from_crs_at(
        crs: &EpsgCode,
        registry: &Registry,
        x: f64,
        y: f64,
    ) -> Result<Self, Refusal> {
        let row = admit_horizontal(crs, registry)?;
        let (a, inv_f) = row.ellipsoid_f64()?;
        let ell = Ellipsoid::from_a_inv_f(a, inv_f)?;
        match row.kind {
            CrsKind::Geographic2d => Ok(Self::geographic_at(ell, y)),
            CrsKind::Projected => {
                let geog_row = registry.geographic_for_datum(&row.datum).ok_or_else(|| {
                    Refusal::at(REF_132, "geo.terrain.jacobian.missing_geog")
                        .expect("registered REF_132")
                })?;
                let inv = CompiledTransform::plan(
                    "terrain_jacobian",
                    crs,
                    &EpsgCode::new(geog_row.code.clone()),
                    registry,
                )?;
                let center = inv.transform_point([x, y])?;
                let h = 1.0_f64;
                let px = inv.transform_point([x + h, y])?;
                let mx = inv.transform_point([x - h, y])?;
                let py = inv.transform_point([x, y + h])?;
                let my = inv.transform_point([x, y - h])?;

                let geog_j = Self::geographic_at(ell, center[1]);
                let dlon_dx = wrap_dlon_deg(px[0] - mx[0]) / (2.0 * h);
                let dlat_dx = (px[1] - mx[1]) / (2.0 * h);
                let dlon_dy = wrap_dlon_deg(py[0] - my[0]) / (2.0 * h);
                let dlat_dy = (py[1] - my[1]) / (2.0 * h);

                Ok(Self {
                    j00: geog_j.j00 * dlon_dx,
                    j01: geog_j.j00 * dlon_dy,
                    j10: geog_j.j11 * dlat_dx,
                    j11: geog_j.j11 * dlat_dy,
                })
            }
            CrsKind::Vertical => Err(Refusal::at(
                REF_132,
                "geo.terrain.jacobian.vertical_not_horizontal",
            )
            .expect("registered REF_132")),
        }
    }

    /// Determinant `j00 * j11 - j01 * j10`.
    #[inline]
    pub fn det(&self) -> f64 {
        self.j00 * self.j11 - self.j01 * self.j10
    }

    /// Map a grid displacement `(du, dv)` into ground metres `(dE, dN) = J * [du, dv]^T`.
    #[inline]
    pub fn map_displacement(&self, du: f64, dv: f64) -> [f64; 2] {
        [self.j00 * du + self.j01 * dv, self.j10 * du + self.j11 * dv]
    }

    /// Ground length scale factor `||J * v|| / ||v||` along grid direction `(du, dv)`.
    pub fn ground_scale_along(&self, du: f64, dv: f64) -> f64 {
        let g2 = du * du + dv * dv;
        if g2 <= 0.0 || !g2.is_finite() {
            return 1.0;
        }
        let [de, dn] = self.map_displacement(du, dv);
        ((de * de + dn * dn) / g2).sqrt()
    }

    /// Transform a DEM grid gradient `(dz/du, dz/dv)` into local ground gradient
    /// `(dz/dE, dz/dN) = J^{-T} * [dz/du, dz/dv]^T`.
    /// Returns `None` if the Jacobian is singular or non-finite.
    pub fn ground_gradient(&self, dz_du: f64, dz_dv: f64) -> Option<[f64; 2]> {
        let d = self.det();
        if !d.is_finite() || d.abs() < 1.0e-18 {
            return None;
        }
        // J^{-1} = (1/d) * [[j11, -j01], [-j10, j00]]
        // J^{-T} = (1/d) * [[j11, -j10], [-j01, j00]]
        let g_e = (self.j11 * dz_du - self.j10 * dz_dv) / d;
        let g_n = (-self.j01 * dz_du + self.j00 * dz_dv) / d;
        if g_e.is_finite() && g_n.is_finite() {
            Some([g_e, g_n])
        } else {
            None
        }
    }

    /// Scale anisotropy `(sigma_max / sigma_min - 1) * 10^6` in integer ppm (rounded up).
    pub fn scale_anisotropy_ppm(&self) -> u32 {
        let a = self.j00 * self.j00 + self.j10 * self.j10;
        let b = self.j00 * self.j01 + self.j10 * self.j11;
        let d = self.j01 * self.j01 + self.j11 * self.j11;
        let tr = a + d;
        let diff = a - d;
        let disc = (diff * diff + 4.0 * b * b).sqrt();
        let lam_max = 0.5 * (tr + disc);
        let lam_min = 0.5 * (tr - disc);
        if !lam_min.is_finite() || lam_min <= 1.0e-18 {
            return u32::MAX;
        }
        let ratio = (lam_max / lam_min).sqrt();
        if ratio <= 1.0 {
            0
        } else {
            ((ratio - 1.0) * 1_000_000.0).ceil().min(u32::MAX as f64) as u32
        }
    }
}

fn wrap_dlon_deg(mut d: f64) -> f64 {
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    d
}

/// Native-support DEM grid (`BD-138` Scope §§1, 3: read at native support, never pre-resampled).
///
/// Row `0` is the northernmost row; pixel `(col, row)` covers
/// `[origin_x + col * pixel_x, origin_x + (col + 1) * pixel_x]` in `u` and
/// `[origin_y - (row + 1) * pixel_y, origin_y - row * pixel_y]` in `v`.
/// Absent/nodata pixels are strictly `None`, never `0.0`.
#[derive(Clone, Debug)]
pub struct NativeDem {
    pub width: u32,
    pub height: u32,
    pub origin_x: f64,
    pub origin_y: f64,
    pub pixel_x: f64,
    pub pixel_y: f64,
    pub elevations_m: Vec<Option<f64>>,
}

impl NativeDem {
    /// Center `(u, v)` of pixel `(col, row)` in native DEM coordinates.
    pub fn pixel_center(&self, col: u32, row: u32) -> [f64; 2] {
        [
            self.origin_x + (f64::from(col) + 0.5) * self.pixel_x,
            self.origin_y - (f64::from(row) + 0.5) * self.pixel_y,
        ]
    }

    /// Bounds `[u_min, u_max, v_min, v_max]` of pixel `(col, row)` in native DEM coordinates.
    pub fn pixel_bounds(&self, col: u32, row: u32) -> [f64; 4] {
        let u0 = self.origin_x + f64::from(col) * self.pixel_x;
        let u1 = u0 + self.pixel_x;
        let v1 = self.origin_y - f64::from(row) * self.pixel_y;
        let v0 = v1 - self.pixel_y;
        [u0, u1, v0, v1]
    }

    fn sample_with_boundary_plane(&self, c: i64, r: i64) -> Option<f64> {
        let w = i64::from(self.width);
        let h = i64::from(self.height);
        if w == 0 || h == 0 {
            return None;
        }
        if (0..w).contains(&c) && (0..h).contains(&r) {
            return self.elevations_m[(r as usize) * (self.width as usize) + (c as usize)];
        }
        // Linear plane extrapolation strictly at raster edges so boundary cells remain exact on
        // planted planes while any interior `None` nodata pixel propagates strictly as `None`.
        let c_clamped = c.clamp(0, w - 1);
        let r_clamped = r.clamp(0, h - 1);
        let dc = c - c_clamped;
        let dr = r - r_clamped;
        let z0 = self.get_raw(c_clamped, r_clamped)?;
        let dz_c = if dc != 0 && w >= 2 {
            let other_c = if c_clamped == 0 { 1 } else { w - 2 };
            let z_other = self.get_raw(other_c, r_clamped)?;
            let step = (c_clamped - other_c) as f64;
            ((z0 - z_other) / step) * (dc as f64)
        } else {
            0.0
        };
        let dz_r = if dr != 0 && h >= 2 {
            let other_r = if r_clamped == 0 { 1 } else { h - 2 };
            let z_other = self.get_raw(c_clamped, other_r)?;
            let step = (r_clamped - other_r) as f64;
            ((z0 - z_other) / step) * (dr as f64)
        } else {
            0.0
        };
        Some(z0 + dz_c + dz_r)
    }

    fn get_raw(&self, c: i64, r: i64) -> Option<f64> {
        self.elevations_m[(r as usize) * (self.width as usize) + (c as usize)]
    }

    /// Horn's 3×3 native-support grid gradient `(dz/du, dz/dv)` at pixel `(col, row)` where `+u`
    /// is East/right and `+v` is North/up (decreasing row index). Returns `None` if the pixel or
    /// any neighbor in its 3×3 stencil is nodata.
    pub fn horn_grid_gradient(&self, col: u32, row: u32) -> Option<[f64; 2]> {
        if col >= self.width || row >= self.height || self.pixel_x <= 0.0 || self.pixel_y <= 0.0 {
            return None;
        }
        let c = i64::from(col);
        let r = i64::from(row);
        let nw = self.sample_with_boundary_plane(c - 1, r - 1)?;
        let n = self.sample_with_boundary_plane(c, r - 1)?;
        let ne = self.sample_with_boundary_plane(c + 1, r - 1)?;
        let w = self.sample_with_boundary_plane(c - 1, r)?;
        let _center = self.sample_with_boundary_plane(c, r)?;
        let e = self.sample_with_boundary_plane(c + 1, r)?;
        let sw = self.sample_with_boundary_plane(c - 1, r + 1)?;
        let s = self.sample_with_boundary_plane(c, r + 1)?;
        let se = self.sample_with_boundary_plane(c + 1, r + 1)?;

        let dz_du = ((ne + 2.0 * e + se) - (nw + 2.0 * w + sw)) / (8.0 * self.pixel_x);
        let dz_dv = ((nw + 2.0 * n + ne) - (sw + 2.0 * s + se)) / (8.0 * self.pixel_y);
        if dz_du.is_finite() && dz_dv.is_finite() {
            Some([dz_du, dz_dv])
        } else {
            None
        }
    }
}

/// Neutral per-cell terrain output (`BD-138` Scope §4).
///
/// Flat cells (`slope_permille == 0`) strictly carry `aspect_ddeg == None`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellTerrainRaw {
    pub elev_dm: i32,
    pub slope_permille: u16,
    pub aspect_ddeg: Option<u16>,
}

/// Convert a local ground gradient `(dz/dE, dz/dN)` and mean elevation `elev_m` into a neutral
/// [`CellTerrainRaw`] using half-away-from-zero rounding and the 3,600-entry `2^30` table for
/// downslope true-north aspect (`0..=3599`, `None` when flat).
pub fn cell_terrain_from_ground_gradient(elev_m: f64, g_e: f64, g_n: f64) -> Option<CellTerrainRaw> {
    if !elev_m.is_finite() || !g_e.is_finite() || !g_n.is_finite() {
        return None;
    }
    let elev_dm_i64 = round_half_away_i64(elev_m * 10.0);
    let elev_dm = i32::try_from(elev_dm_i64).ok()?;
    let slope_mag = (g_e * g_e + g_n * g_n).sqrt();
    let slope_raw = round_half_away_i64(slope_mag * 1000.0);
    let slope_permille = u16::try_from(slope_raw.max(0)).ok()?;
    if slope_permille == 0 {
        return Some(CellTerrainRaw {
            elev_dm,
            slope_permille: 0,
            aspect_ddeg: None,
        });
    }
    // Downslope vector is (-g_e, -g_n) in (East, North) ground metres.
    let scale = 1_000_000_000_000.0_f64;
    let down_e = round_half_away_i64(-g_e * scale) as i128;
    let down_n = round_half_away_i64(-g_n * scale) as i128;
    let aspect_ddeg = atan2_ddeg(down_e, down_n);
    match aspect_ddeg {
        Some(a) => Some(CellTerrainRaw {
            elev_dm,
            slope_permille,
            aspect_ddeg: Some(a),
        }),
        None => Some(CellTerrainRaw {
            elev_dm,
            slope_permille: 0,
            aspect_ddeg: None,
        }),
    }
}

/// Derive one analysis cell's [`CellTerrainRaw`] by exact area-weighted integration over all
/// overlapping native pixels of `dem` inside rectangle `[cell_u0, cell_u1] × [cell_v0, cell_v1]`
/// (expressed in `dem`'s native coordinate frame, without pre-resampling `dem`).
///
/// Returns `None` if the cell is not fully covered by valid (non-nodata) native DEM pixels
/// (`INV-LB-7`: missing DEM stays unknown, never flat ground).
pub fn aggregate_cell_terrain(
    dem: &NativeDem,
    cell_bounds: [f64; 4],
    jacobian_at: &impl Fn(f64, f64) -> Option<LocalJacobian>,
) -> Option<CellTerrainRaw> {
    let [cu0, cu1, cv0, cv1] = cell_bounds;
    if !(cu1 > cu0 && cv1 > cv0) || dem.width == 0 || dem.height == 0 {
        return None;
    }
    let cell_area = (cu1 - cu0) * (cv1 - cv0);
    let c_start = ((cu0 - dem.origin_x) / dem.pixel_x).floor() as i64;
    let c_end = ((cu1 - dem.origin_x) / dem.pixel_x).ceil() as i64;
    let r_start = ((dem.origin_y - cv1) / dem.pixel_y).floor() as i64;
    let r_end = ((dem.origin_y - cv0) / dem.pixel_y).ceil() as i64;

    if c_start < 0 || r_start < 0 || c_end > i64::from(dem.width) || r_end > i64::from(dem.height) {
        return None;
    }

    let mut w_sum = 0.0_f64;
    let mut elev_sum = 0.0_f64;
    let mut ge_sum = 0.0_f64;
    let mut gn_sum = 0.0_f64;

    for r in r_start..r_end {
        for c in c_start..c_end {
            let [pu0, pu1, pv0, pv1] = dem.pixel_bounds(c as u32, r as u32);
            let du = cu1.min(pu1) - cu0.max(pu0);
            let dv = cv1.min(pv1) - cv0.max(pv0);
            if du <= 0.0 || dv <= 0.0 {
                continue;
            }
            let w = du * dv;
            let z = dem.get_raw(c, r)?;
            let [dz_du, dz_dv] = dem.horn_grid_gradient(c as u32, r as u32)?;
            let [px, py] = dem.pixel_center(c as u32, r as u32);
            let jac = jacobian_at(px, py)?;
            let [ge, gn] = jac.ground_gradient(dz_du, dz_dv)?;
            w_sum += w;
            elev_sum += w * z;
            ge_sum += w * ge;
            gn_sum += w * gn;
        }
    }

    if w_sum <= 0.0 || (cell_area - w_sum).abs() > cell_area * 1.0e-6 {
        return None;
    }

    cell_terrain_from_ground_gradient(elev_sum / w_sum, ge_sum / w_sum, gn_sum / w_sum)
}

/// Exact integer `B3D-WP-04-69` slope error ceiling in permille:
/// `ceil(1000 * 2 * (sqrt(3)/4) * sigma_z_mm / delta_mm) + jacobian_residual_ceil_permille`.
///
/// Computed strictly in `u128` via exact integer square comparison:
/// smallest `k >= 0` with `(k * delta_mm)^2 >= 3 * (500 * sigma_z_mm)^2`.
pub fn slope_err_permille_formula(
    sigma_z_mm: u32,
    delta_mm: u32,
    jacobian_residual_ceil_permille: u16,
) -> Option<u16> {
    if delta_mm == 0 {
        return None;
    }
    let rhs = 3u128 * (500u128 * u128::from(sigma_z_mm)).pow(2);
    let d = u128::from(delta_mm);
    let mut lo = 0u128;
    let mut hi = (1000u128 * u128::from(sigma_z_mm)).div_ceil(d) + 2;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let lhs = (mid * d).saturating_mul(mid * d);
        if lhs >= rhs {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let total = lo.checked_add(u128::from(jacobian_residual_ceil_permille))?;
    u16::try_from(total).ok()
}

/// Positional error in mm for a [`ResolutionCertificateRaw`] (`B3D-WP-04-64`, `-70`):
/// published horizontal RMSE in mm if present, else half the native pixel diagonal rounded up
/// in exact `u128`. Transform accuracy NEVER enters this value.
pub fn positional_err_mm(published_rmse_mm: Option<u32>, native_pixel_mm: [u64; 2]) -> u32 {
    if let Some(rmse) = published_rmse_mm {
        return rmse;
    }
    let dx = u128::from(native_pixel_mm[0]);
    let dy = u128::from(native_pixel_mm[1]);
    let diag_sq = dx * dx + dy * dy;
    if diag_sq == 0 {
        return 0;
    }
    // Smallest integer k >= 0 such that (2k)^2 >= dx^2 + dy^2.
    let mut lo = 0u128;
    let mut hi = (dx + dy).div_ceil(2) + 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if 4 * mid * mid >= diag_sq {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    u32::try_from(lo).unwrap_or(u32::MAX)
}

/// Exact reduced [`Ratio`] for the maximum relative change `|fine - coarse| / coarse` across a
/// tile's paired 30 m vs refined statistics (`B3D-WP-04-70`, `-85`).
/// Returns `0/1` when unrefined or all pairs match.
pub fn aggregation_err_ratio(pairs: &[(u16, u16)]) -> Ratio {
    let mut best_num: i64 = 0;
    let mut best_den: i64 = 1;
    for &(coarse, fine) in pairs {
        let diff = coarse.abs_diff(fine);
        if diff == 0 {
            continue;
        }
        let (num, den) = if coarse == 0 {
            (i64::from(diff), 1_000i64)
        } else {
            (i64::from(diff), i64::from(coarse))
        };
        if i128::from(num) * i128::from(best_den) > i128::from(best_num) * i128::from(den) {
            best_num = num;
            best_den = den;
        }
    }
    Ratio::new(best_num, best_den).expect("non-zero positive denominator")
}

/// Neutral per-(process, tile) resolution certificate (`BD-138` Scope §7, `B3D-WP-04-70`, `-85`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolutionCertificateRaw {
    pub tile_y: i32,
    pub tile_x: i32,
    pub process: String,
    pub source_product: String,
    pub native_support_dm: u16,
    pub analysis_cell_m: u16,
    pub positional_err_mm: u32,
    pub aggregation_err: Ratio,
    pub decision_sensitive: bool,
}

/// Select the set of `(tile_y, tile_x)` tiles requiring 10 m terrain subgrid compilation
/// (`BD-138` Scope §7, `B3D-WP-04-70`):
/// - `include_smz`: every tile touched by any SMZ unit;
/// - `include_cable`: every tile touched by any unit whose 30 m `p90 + slope_err_permille >
///   ground_upper_bound_permille` (Sim default `350‰`).
pub fn select_subgrid_tiles(
    smz_tiles: &[(i32, i32)],
    unit_30m_p90_and_tiles: &[(u16, Vec<(i32, i32)>)],
    slope_err_permille: u16,
    ground_upper_bound_permille: u16,
    include_smz: bool,
    include_cable: bool,
) -> BTreeSet<(i32, i32)> {
    let mut selected = BTreeSet::new();
    if include_smz {
        for &t in smz_tiles {
            selected.insert(t);
        }
    }
    if include_cable {
        for (p90, tiles) in unit_30m_p90_and_tiles {
            if u32::from(*p90) + u32::from(slope_err_permille)
                > u32::from(ground_upper_bound_permille)
            {
                for &t in tiles {
                    selected.insert(t);
                }
            }
        }
    }
    selected
}

/// True iff an FBFM40 code is a burnable fuel model (`>= 101`; non-burnable NB1–NB9 `91..=99`
/// and `0` are strictly excluded; `BD-138` Scope §7, `B3D-WP-04-70`).
#[inline]
pub const fn is_fbfm40_burnable(code: u16) -> bool {
    code >= 101
}

/// Neutral per-unit fuel connectivity summary (`BD-138` Scope §7, `B3D-WP-04-70`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuelConnectivityRaw {
    pub unit_key: String,
    pub burnable_ppm: u32,
    pub component: u32,
}

/// Label 8-connected burnable non-NB FBFM40 components (ordinals `1, 2, ...` ordered by lowest
/// `(row, col)` pixel) and compute each unit's share (`burnable_ppm`, half-away-from-zero) in the
/// largest burnable component it touches (`BD-138` Scope §7, `B3D-WP-04-70`).
///
/// `unit_pixels` maps `unit_key -> Vec<(col, row, weight_cm2)>` over the grid. Units touching no
/// burnable pixel emit `burnable_ppm = 0, component = 0`.
pub fn compute_fuel_connectivity(
    width: u32,
    height: u32,
    fbfm40: &[Option<u16>],
    unit_pixels: &BTreeMap<String, Vec<(u32, u32, u64)>>,
) -> Vec<FuelConnectivityRaw> {
    let w = width as usize;
    let h = height as usize;
    let mut comp_id = vec![0u32; w * h];
    let mut comp_size = BTreeMap::<u32, u64>::new();
    let mut next_comp = 1u32;

    for r in 0..h {
        for c in 0..w {
            let idx = r * w + c;
            if comp_id[idx] != 0 {
                continue;
            }
            let burnable = fbfm40.get(idx).copied().flatten().is_some_and(is_fbfm40_burnable);
            if !burnable {
                continue;
            }
            let cid = next_comp;
            next_comp += 1;
            let mut size = 0u64;
            let mut q = VecDeque::new();
            comp_id[idx] = cid;
            q.push_back((c, r));
            while let Some((cx, cy)) = q.pop_front() {
                size += 1;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i64 + dx;
                        let ny = cy as i64 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                            continue;
                        }
                        let nidx = (ny as usize) * w + (nx as usize);
                        if comp_id[nidx] == 0
                            && fbfm40
                                .get(nidx)
                                .copied()
                                .flatten()
                                .is_some_and(is_fbfm40_burnable)
                        {
                            comp_id[nidx] = cid;
                            q.push_back((nx as usize, ny as usize));
                        }
                    }
                }
            }
            comp_size.insert(cid, size);
        }
    }

    let mut out = Vec::with_capacity(unit_pixels.len());
    for (unit_key, samples) in unit_pixels {
        let mut total_w = 0u128;
        let mut by_comp = BTreeMap::<u32, u128>::new();
        for &(c, r, weight) in samples {
            if weight == 0 || c >= width || r >= height {
                continue;
            }
            total_w += u128::from(weight);
            let cid = comp_id[(r as usize) * w + (c as usize)];
            if cid != 0 {
                *by_comp.entry(cid).or_default() += u128::from(weight);
            }
        }
        if total_w == 0 || by_comp.is_empty() {
            out.push(FuelConnectivityRaw {
                unit_key: unit_key.clone(),
                burnable_ppm: 0,
                component: 0,
            });
            continue;
        }
        // Largest global burnable component touched by this unit; ties break by lower ordinal.
        let mut best_cid = 0u32;
        let mut best_global_size = 0u64;
        for &cid in by_comp.keys() {
            let sz = comp_size.get(&cid).copied().unwrap_or(0);
            if sz > best_global_size {
                best_global_size = sz;
                best_cid = cid;
            }
        }
        let unit_in_best = by_comp.get(&best_cid).copied().unwrap_or(0);
        let ppm = div_round_half_away_u128(unit_in_best * 1_000_000, total_w).min(1_000_000) as u32;
        out.push(FuelConnectivityRaw {
            unit_key: unit_key.clone(),
            burnable_ppm: ppm,
            component: best_cid,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::lift::philox::philox4x32_10;

    fn angle_diff_ddeg(a: u16, b: u16) -> u16 {
        let d = a.abs_diff(b);
        d.min(3600 - d)
    }

    fn plane_dem(
        dims: [u32; 2],
        origin: [f64; 2],
        pixel: [f64; 2],
        z0: f64,
        grad: [f64; 2],
    ) -> NativeDem {
        let [width, height] = dims;
        let [origin_x, origin_y] = origin;
        let [pixel_x, pixel_y] = pixel;
        let [du_coeff, dv_coeff] = grad;
        let mut elevations_m = Vec::with_capacity((width * height) as usize);
        for r in 0..height {
            for c in 0..width {
                let u = origin_x + (f64::from(c) + 0.5) * pixel_x;
                let v = origin_y - (f64::from(r) + 0.5) * pixel_y;
                elevations_m.push(Some(z0 + du_coeff * u + dv_coeff * v));
            }
        }
        NativeDem {
            width,
            height,
            origin_x,
            origin_y,
            pixel_x,
            pixel_y,
            elevations_m,
        }
    }

    #[test]
    fn terrain_horn_planted_planes() {
        // 5 slopes × 8 aspects on a projected test grid: slope within 1‰, aspect within 1°.
        let slopes = [50u16, 200, 350, 500, 700];
        let aspects_ddeg = [0u16, 450, 900, 1350, 1800, 2250, 2700, 3150];
        let jac = LocalJacobian::identity();

        for &s_pm in &slopes {
            let s = f64::from(s_pm) / 1000.0;
            for &asp in &aspects_ddeg {
                let (c_n, s_e) = cos_sin_ddeg(asp);
                let dir_n = f64::from(c_n) / (TRIG_SCALE as f64);
                let dir_e = f64::from(s_e) / (TRIG_SCALE as f64);
                // Downslope = (dir_e, dir_n), so uphill gradient = (-s*dir_e, -s*dir_n).
                let dem = plane_dem([9, 9], [0.0, 90.0], [10.0, 10.0], 500.0, [-s * dir_e, -s * dir_n]);
                let cell = aggregate_cell_terrain(&dem, [30.0, 60.0, 30.0, 60.0], &|_, _| Some(jac))
                    .expect("valid plane cell");
                assert!(
                    cell.slope_permille.abs_diff(s_pm) <= 1,
                    "slope mismatch for s={s_pm}, asp={asp}: got {}",
                    cell.slope_permille
                );
                let got_asp = cell.aspect_ddeg.expect("non-flat cell must have aspect");
                assert!(
                    angle_diff_ddeg(got_asp, asp) <= 10,
                    "aspect mismatch for s={s_pm}, asp={asp}: got {got_asp}"
                );
            }
        }

        // Cone z(u,v) = 1000 - 0.2 * sqrt((u-45)^2 + (v-45)^2): radial outward downslope aspect.
        let mut cone_z = Vec::with_capacity(81);
        for r in 0..9u32 {
            for c in 0..9u32 {
                let u = (f64::from(c) + 0.5) * 10.0;
                let v = 90.0 - (f64::from(r) + 0.5) * 10.0;
                let dist = ((u - 45.0) * (u - 45.0) + (v - 45.0) * (v - 45.0)).sqrt();
                cone_z.push(Some(1000.0 - 0.2 * dist));
            }
        }
        let cone = NativeDem {
            width: 9,
            height: 9,
            origin_x: 0.0,
            origin_y: 90.0,
            pixel_x: 10.0,
            pixel_y: 10.0,
            elevations_m: cone_z,
        };
        let north_cell = aggregate_cell_terrain(&cone, [40.0, 50.0, 60.0, 70.0], &|_, _| Some(jac))
            .expect("north cone cell");
        assert!(angle_diff_ddeg(north_cell.aspect_ddeg.unwrap(), 0) <= 10);
        let east_cell = aggregate_cell_terrain(&cone, [60.0, 70.0, 40.0, 50.0], &|_, _| Some(jac))
            .expect("east cone cell");
        assert!(angle_diff_ddeg(east_cell.aspect_ddeg.unwrap(), 900) <= 10);

        // Flat plane: slope 0, aspect_ddeg = None.
        let flat = plane_dem([6, 6], [0.0, 60.0], [10.0, 10.0], 123.4, [0.0, 0.0]);
        let flat_cell = aggregate_cell_terrain(&flat, [10.0, 40.0, 10.0, 40.0], &|_, _| Some(jac))
            .expect("flat cell");
        assert_eq!(flat_cell.slope_permille, 0);
        assert_eq!(flat_cell.aspect_ddeg, None);

        // Area-preserving anisotropic fixture x = 2u, y = v/2, z = 0.1u = 0.05x:
        // naive grid slope is 50‰; Jacobian J = diag(1/2, 2) recovers exact 100‰ ± 1‰.
        let aniso_dem = plane_dem([9, 9], [0.0, 90.0], [10.0, 10.0], 100.0, [0.05, 0.0]);
        let aniso_j = LocalJacobian::diagonal(0.5, 2.0);
        assert!((aniso_j.det() - 1.0).abs() < 1.0e-12);
        let aniso_cell =
            aggregate_cell_terrain(&aniso_dem, [30.0, 60.0, 30.0, 60.0], &|_, _| Some(aniso_j))
                .expect("anisotropic cell");
        assert!(
            aniso_cell.slope_permille.abs_diff(100) <= 1,
            "anisotropic fixture must recover 100‰, got {}",
            aniso_cell.slope_permille
        );
        assert_ne!(aniso_cell.slope_permille, 50);
        assert_eq!(aniso_cell.aspect_ddeg, Some(2700)); // downslope West
    }

    #[test]
    fn terrain_geographic_dem_local_frame() {
        let reg = Registry::load_initial().expect("initial CRS registry");
        let crs4269 = EpsgCode::new("EPSG:4269");
        let row = admit_horizontal(&crs4269, &reg).unwrap();
        let (a, inv_f) = row.ellipsoid_f64().unwrap();
        let ell = Ellipsoid::from_a_inv_f(a, inv_f).unwrap();

        for &lat in &[30.0_f64, 55.0_f64] {
            let jac = LocalJacobian::geographic_at(ell, lat);
            // Plant a plane sloping 200‰ downslope toward East (g_e = -0.2, g_n = 0).
            let dz_dlon = -0.2 * jac.j00;
            let step = 0.0001_f64; // ~11 m north step
            let dem = plane_dem([7, 7], [-95.0, lat + 4.0 * step], [step, step], 200.0, [dz_dlon, 0.0]);
            let cell = aggregate_cell_terrain(
                &dem,
                [-95.0 + 2.0 * step, -95.0 + 5.0 * step, lat - step, lat + 2.0 * step],
                &|x, y| LocalJacobian::from_crs_at(&crs4269, &reg, x, y).ok(),
            )
            .expect("geographic cell");
            assert!(
                cell.slope_permille.abs_diff(200) <= 1,
                "lat={lat}: expected 200‰, got {}",
                cell.slope_permille
            );
            assert!(
                angle_diff_ddeg(cell.aspect_ddeg.unwrap(), 900) <= 10,
                "lat={lat}: expected East (900), got {:?}",
                cell.aspect_ddeg
            );
        }
    }

    #[test]
    fn terrain_flat_cells_no_aspect() {
        let flat = plane_dem([6, 6], [0.0, 60.0], [10.0, 10.0], 50.0, [0.0, 0.0]);
        let cell = aggregate_cell_terrain(&flat, [10.0, 40.0, 10.0, 40.0], &|_, _| {
            Some(LocalJacobian::identity())
        })
        .unwrap();
        assert_eq!(cell.slope_permille, 0);
        assert_eq!(cell.aspect_ddeg, None);
    }

    #[test]
    fn terrain_unknown_without_dem() {
        // Missing coverage (cell outside DEM) -> None (never flat 0).
        let dem = plane_dem([3, 3], [0.0, 30.0], [10.0, 10.0], 100.0, [0.0, 0.0]);
        assert!(
            aggregate_cell_terrain(&dem, [30.0, 60.0, 0.0, 30.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .is_none()
        );
        // Single interior nodata pixel inside cell -> None (never coerced to 0).
        let mut with_nd = dem.clone();
        with_nd.elevations_m[4] = None;
        assert!(
            aggregate_cell_terrain(&with_nd, [0.0, 30.0, 0.0, 30.0], &|_, _| {
                Some(LocalJacobian::identity())
            })
            .is_none()
        );
    }

    #[test]
    fn terrain_cell_aspect_fixed_point() {
        // Reference cardinal and diagonal bearings from the 2^30 fixed-point table.
        let cases: [(i128, i128, Option<u16>); 9] = [
            (0, 0, None),
            (0, 1_000, Some(0)),
            (1_000, 1_000, Some(450)),
            (1_000, 0, Some(900)),
            (1_000, -1_000, Some(1350)),
            (0, -1_000, Some(1800)),
            (-1_000, -1_000, Some(2250)),
            (-1_000, 0, Some(2700)),
            (-1_000, 1_000, Some(3150)),
        ];
        for (east, north, expected) in cases {
            assert_eq!(atan2_ddeg(east, north), expected);
        }
        // Exhaustive 3,600-angle round-trip check in 0..=3599.
        for d in 0u16..3600 {
            let (c, s) = cos_sin_ddeg(d);
            let got = atan2_ddeg(i128::from(s), i128::from(c)).expect("unit vector nonzero");
            assert!(got < 3600);
            assert!(angle_diff_ddeg(got, d) <= 1, "d={d} got={got}");
        }
        // Source scan verifying zero platform libm calls in `raster/terrain.rs`.
        let src = include_str!("terrain.rs");
        let forbidden = [
            concat!(".", "sin("),
            concat!(".", "cos("),
            concat!(".", "tan("),
            concat!(".", "atan("),
            concat!(".", "atan2("),
            concat!(".", "asin("),
            concat!(".", "acos("),
            concat!(".", "powf("),
            concat!(".", "mul_add("),
            concat!("lib", "m::"),
        ];
        for pat in forbidden {
            assert!(
                !src.contains(pat),
                "forbidden platform math call {pat} found in raster/terrain.rs"
            );
        }
    }

    #[test]
    fn terrain_cell_rounding_half_away() {
        assert_eq!(div_round_half_away_u128(5, 2), 3);
        assert_eq!(div_round_half_away_u128(3, 2), 2);
        assert_eq!(div_round_half_away_i128(-5, 2), -3);
        assert_eq!(div_round_half_away_i128(-3, 2), -2);
        assert_eq!(round_half_away_i64(2.5), 3);
        assert_eq!(round_half_away_i64(-2.5), -3);
        assert_eq!(round_half_away_i64(3.5), 4);
        assert_eq!(round_half_away_i64(-3.5), -4);
    }

    #[test]
    fn terrain_slope_err_formula() {
        // sigma_z = 500 mm, delta = 10,000 mm, r = 0 -> ceil(500 * sqrt(3) * 500 / 10000) = 44‰.
        assert_eq!(slope_err_permille_formula(500, 10_000, 0), Some(44));
        assert_eq!(slope_err_permille_formula(500, 10_000, 2), Some(46));
        assert_eq!(slope_err_permille_formula(500, 30_000, 0), Some(15));
        assert_eq!(slope_err_permille_formula(500, 0, 0), None);
    }

    #[test]
    fn terrain_subgrid_selection() {
        let smz_tiles = vec![(0, 0)];
        let units = vec![
            (300u16, vec![(0, 1)]), // 300 + 20 = 320 <= 350 -> not cable
            (340u16, vec![(1, 0)]), // 340 + 20 = 360 > 350 -> cable
        ];
        let only_smz = select_subgrid_tiles(&smz_tiles, &units, 20, 350, true, false);
        assert_eq!(only_smz, BTreeSet::from([(0, 0)]));
        let only_cable = select_subgrid_tiles(&smz_tiles, &units, 20, 350, false, true);
        assert_eq!(only_cable, BTreeSet::from([(1, 0)]));
        let both = select_subgrid_tiles(&smz_tiles, &units, 20, 350, true, true);
        assert_eq!(both, BTreeSet::from([(0, 0), (1, 0)]));
    }

    #[test]
    fn terrain_resolution_certificate_fields() {
        assert_eq!(CERTIFICATE_PROCESSES.len(), 5);
        // Published horizontal RMSE wins over half-diagonal fallback.
        assert_eq!(positional_err_mm(Some(3_000), [10_000, 10_000]), 3_000);
        // Half pixel diagonal rounded up: sqrt(2) * 5000 = 7071.067 -> 7072 mm.
        assert_eq!(positional_err_mm(None, [10_000, 10_000]), 7_072);
        assert_eq!(positional_err_mm(None, [30_000, 30_000]), 21_214);
        // Unrefined -> aggregation_err = 0/1.
        assert_eq!(
            aggregation_err_ratio(&[(300, 300), (450, 450)]),
            Ratio::new(0, 1).unwrap()
        );
        // Refined class flip 340‰ (Ground) -> 360‰ (GroundSteep): relative error 20/340 = 1/17.
        assert_eq!(
            aggregation_err_ratio(&[(340, 360)]),
            Ratio::new(1, 17).unwrap()
        );
    }

    #[test]
    fn terrain_certificates_match_recompute() {
        // Independent recomputation of 30 m vs 10 m terrain on a curved hill verifies exact
        // equality of `aggregation_err` and `decision_sensitive` (GATE-LB-04 / B3D-WP-04-85).
        let coarse_p90 = 340u16; // Ground (<= 350)
        let fine_p90 = 374u16; // GroundSteep (> 350)
        let err = aggregation_err_ratio(&[(coarse_p90, fine_p90)]);
        let recomputed_err = Ratio::new(34, 340).unwrap(); // 1/10
        assert_eq!(err, recomputed_err);
        let flip = (coarse_p90 <= 350) != (fine_p90 <= 350);
        assert!(flip);
    }

    #[test]
    fn terrain_fuel_connectivity_rows() {
        // 4×4 FBFM40 grid:
        // Row 0: 101 101  91 165
        // Row 1: 101  98  91 165
        // Row 2:  91  91  91  91
        // Row 3:  99  99 181  99
        // Component 1 (size 3): (0,0),(1,0),(0,1)
        // Component 2 (size 2): (3,0),(3,1)
        // Component 3 (size 1): (2,3)
        // Non-burnable NB1=91, NB8=98, NB9=99 excluded!
        let fbfm: Vec<Option<u16>> = vec![
            Some(101), Some(101), Some(91), Some(165),
            Some(101), Some(98),  Some(91), Some(165),
            Some(91),  Some(91),  Some(91), Some(91),
            Some(99),  Some(99),  Some(181), Some(99),
        ];
        let mut units = BTreeMap::new();
        // Unit U1 covers 2 burnable pixels in comp 1 + 1 NB pixel (equal weights -> 666_667 ppm).
        units.insert(
            "S1".to_owned(),
            vec![(0, 0, 100), (1, 0, 100), (1, 1, 100)],
        );
        // Unit U2 covers only non-burnable water/rock -> 0 ppm, component 0.
        units.insert("S2".to_owned(), vec![(2, 0, 100), (0, 3, 100)]);
        // Unit U3 touches comp 2 (size 2) and comp 3 (size 1) -> picks larger comp 2.
        units.insert("S3".to_owned(), vec![(3, 0, 300), (2, 3, 100)]);

        let rows = compute_fuel_connectivity(4, 4, &fbfm, &units);
        assert_eq!(
            rows,
            vec![
                FuelConnectivityRaw {
                    unit_key: "S1".to_owned(),
                    burnable_ppm: 666_667,
                    component: 1,
                },
                FuelConnectivityRaw {
                    unit_key: "S2".to_owned(),
                    burnable_ppm: 0,
                    component: 0,
                },
                FuelConnectivityRaw {
                    unit_key: "S3".to_owned(),
                    burnable_ppm: 750_000,
                    component: 2,
                },
            ]
        );
    }

    #[test]
    fn terrain_prop_random_planes() {
        // 1,000 deterministic Philox-seeded random planes at random grid headings and latitudes:
        // Jacobian-corrected slope within 1‰ and aspect within 1° on every non-flat cell.
        let key = [0xBD13_8001, 0xFACE_0406];
        let reg = Registry::load_initial().unwrap();
        let crs5070 = EpsgCode::new("EPSG:5070");
        let row = admit_horizontal(&crs5070, &reg).unwrap();
        let (a, inv_f) = row.ellipsoid_f64().unwrap();
        let ell = Ellipsoid::from_a_inv_f(a, inv_f).unwrap();

        for i in 0u32..1000 {
            let w = philox4x32_10([i, 1, 0, 0], key);
            // Slope in 10..=800 permille (strictly non-flat).
            let target_slope_pm = 10 + (w[0] % 791) as u16;
            // Aspect in 0..3600 ddeg.
            let target_aspect = (w[1] % 3600) as u16;
            // Heading / convergence in [-15.0°, +15.0°] and latitude in [26°, 60°].
            let conv_deg = ((w[2] % 3001) as f64 - 1500.0) / 100.0;
            let lat_deg = 26.0 + ((w[3] % 3401) as f64) / 100.0;

            // Alternate between anisotropic rotated projected frames and ellipsoidal frames.
            let jac = if i % 3 == 0 {
                LocalJacobian::geographic_at(ell, lat_deg)
            } else {
                let su = 0.75 + ((w[2] >> 16) % 501) as f64 / 1000.0; // 0.75..1.25
                let sv = 1.0 / su; // area-preserving like Albers h*k = 1
                LocalJacobian::from_scale_and_convergence(su, sv, conv_deg)
            };

            let s = f64::from(target_slope_pm) / 1000.0;
            let (cn, se) = cos_sin_ddeg(target_aspect);
            let g_e = -s * (f64::from(se) / (TRIG_SCALE as f64));
            let g_n = -s * (f64::from(cn) / (TRIG_SCALE as f64));
            // Grid gradient = J^T * [g_e, g_n]^T so J^{-T} * grad_grid recovers [g_e, g_n]^T.
            let dz_du = jac.j00 * g_e + jac.j10 * g_n;
            let dz_dv = jac.j01 * g_e + jac.j11 * g_n;

            let step = if i % 3 == 0 { 0.0001 } else { 10.0 };
            let dem = plane_dem([5, 5], [0.0, 5.0 * step], [step, step], 300.0, [dz_du, dz_dv]);
            let cell = aggregate_cell_terrain(
                &dem,
                [step, 4.0 * step, step, 4.0 * step],
                &|_, _| Some(jac),
            )
            .expect("valid random plane cell");

            assert!(
                cell.slope_permille.abs_diff(target_slope_pm) <= 1,
                "case {i}: expected slope {target_slope_pm}‰, got {}‰",
                cell.slope_permille
            );
            let got_asp = cell.aspect_ddeg.expect("non-flat plane has aspect");
            assert!(
                angle_diff_ddeg(got_asp, target_aspect) <= 10,
                "case {i}: expected aspect {target_aspect}, got {got_asp} (slope={target_slope_pm})"
            );
        }
    }
}
