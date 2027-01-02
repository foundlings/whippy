# Plan

- [x] #1730, Qew `047bavx5u`. Resolve direct const calls in trailing array lengths and check edited scans.

- [x] #1626, Qew `047anyk2a`. Apply file rule groups and expose opt-in baseline comparison.

- [x] #1727, Qew `047ba00c7`. Resolve String clone and empty constructor in Result matches.

- [x] #1625, Qew `047anyk0d`. Validate workspace targets and related spans in native batches.

- [x] #1722, Qew `047b8sz0b`. Compare bracketed const trait pairs.
- [x] #1723, Qew `047b8yg02`. Compare associated constant equalities.

- [x] #1717, Qew `047b7ozg1`. Resolve duplicate trait paths on borrowed dyn objects.
- [x] #1718, Qew `047b7wecs`. Compare projected Item constraints in where clauses.

- [x] #1627, Qew `047anyk75`. Verify shared native semantic requests across edits, cancellation and missing evidence.

- [x] #1714, Qew `047b66k4z`. Resolve function-local wildcard imports through one public self glob.

## Const arithmetic and generic array returns

- [x] #1710, Qew `047b5ji0u`. Check primitive integer arithmetic tails for const eligibility.
- [x] #1711, Qew `047b5js6y`. Check literal indexing of generic Copy array arguments.

## Explicit map dereferences

- [x] #1708, Qew `047b50sdb`. Check explicit shared and mutable map dereferences and preserve the implicit reference exclusions.

## Callable const functions and forwarded debugging macros

- [x] #1703, Qew `047b49b0d`. Distinguish callable const functions from constant panic expressions.
- [x] #1704, Qew `047b49s9k`. Resolve empty dbg calls through local expression macros.

## Inclusive range arguments and lazy arithmetic fallbacks

- [x] #1699, Qew `047b3d5cx`. Verify inclusive range edits against the receiving parameter.
- [x] #1700, Qew `047b3dxcx`. Retain self-contained arithmetic fallbacks in map_or_else edits.

## Record reconstruction and redundant clones

- [x] #1695, Qew `047b29505`. Check copied self, boxed temporaries and range endpoints.
- [x] #1696, Qew `047b29d82`. Check owned tuple fields and cloned path joins.

## Mutable receivers and inferred pointer casts

- [x] #1691, Qew `047b1fq8k`. Separate receiver mutations from mutable argument writes.
- [x] #1692, Qew `047b1fzap`. Resolve inferred raw pointer constness changes and edits.

## Moves, clone assignments and collection queries

- [x] #1685, Qew `047b06y3j`. Follow break targets returning and_then values.
- [x] #1686, Qew `047b0760h`. Check discarded Vec queries and Option writes.
- [x] #1684, Qew `047azkt9a`. Resolve integer aliases and retain the written name in BITS edits.
- [x] #1681, Qew `047azcxh2`. Distinguish loop headers and single-use membership queries from repeated consumers.
- [x] #1680, Qew `047ayzebe`. Check the dereferenced payload for explicit clone_from on mutable wrapper assignments.
- [x] #1679, Qew `047ayvw38`. Identify adjacent last-use owned clones in direct push and assignment statements.

## Pattern scopes and lazy fallbacks

- [x] #1675, Qew `047ay34d9`. Compare prior local visibility for direct Some patterns and array closure parameters.
- [x] #1676, Qew `047ay3kh3`. Preserve receiver-specific lazy closure edits for string length casts in map_or.

## Direct Rust diagnostics and declared native inputs

- [ ] #1672, Qew `047axqv5k`. Clear strict Clippy findings in resolved rules.
- [ ] #1673, Qew `047axr28c`. Clear strict Clippy findings in syntax rules.
- [ ] #1674, Qew `047axr90u`. Clear strict Clippy findings in the semantic worker.
- [x] #1668, Qew `047ax8u9g`. Distinguish method spellings from free function references and report the unused name span.
- [x] #1667, Qew `047awm64v`. Diagnose unused locals initialized by direct sibling function calls returning u8.
- [x] #1666, Qew `047awkx63`. Resolve direct string keys on standard HashMap parameters and include indexing spans.
- [x] #1662, Qew `047aweid0`. Verify separate disk graphs and reject equal totals with the wrong distribution.
- [ ] #1661, Qew `047awczd9`. Clear strict CLI Clippy diagnostics without relaxing workspace policy.
- [x] #1660, Qew `047avnd5b`. Match direct borrowed Option function calls and their edits.
- [x] #1655, Qew `047av3scx`. Audit per-file query multisets and disk reuse counts.
- [x] #1652, Qew `047au120v`. Prove redundant else after chains of never-returning operators and calls.
- [x] #1648, Qew `047asyuf1`. Check unused simple locals separately from parameters.
- [x] #1647, Qew `047asyuf8`. Distinguish fulfilled and stale indexing expectations in slice accessors.
- [x] #1646, Qew `047asf508`. Compare early successful returns, signature ranges and edit reversals. Keep fixes open.
- [x] #1619, Qew `047anyjrt`. Supply bounded declared file and directory inputs and check per-rule invalidation.

## Source inventory and Result matches

- [x] #1622, Qew `047anyjfa`. Select immutable inventory sources independently of Cargo reachability on Unix.
- [x] #1641, Qew `047ar499r`. Check discarded Result assignments and diverging blocks. Placeholder suggestions remain open.
- [x] #1642, Qew `047ar4947`. Compare byte-slice Result edits with standard method and variant evidence.

## Syntax visitors and constructor eligibility

- [x] #1621, PRs #1639 and #1640, Qew `047anyjmx`. Share the cached parse through bounded, callback-scoped syntax queries. Check two independent visitors and fail closed on invalid requests.
- [x] #1637, PR #1638, Qew `047aq1s9g`. Resolve empty String and Vec constructors and recover three indexed sites. Keep general const evaluation open.

## Local imports, constant functions and plugin contracts

- [x] #1629, PR #1632, Qew `047ao3803`. Check resolved function-local glob leaves and their replacements.
- [x] #1628, PR #1633, Qew `047ao3861`. Check literal integer updates through mutable references.
- [x] #1620, PR #1634, Qew `047anyjc4`. Negotiate per-rule contracts and retain legacy admission.
- [x] #1630, PR #1635, Qew `047aoqo4n`. Validate empty native output buffers before slice construction.
- [x] #1631, Qew `047ap252k`. Check early diverging statements in fallback blocks.
- [x] #1623, Qew `047anyjs7`. Schedule crate and manifest rules on immutable snapshots.
- [x] #1624, Qew `047anyjwi`. Join versioned facts over complete source inventories with a full fallback.
- [ ] #1625 through #1627. Track reports, policy and semantic queries separately.

## Annotations, collections and equality

- [x] #1226, PR #1233, Qew `0478i8ke3`. Detect selected redundant concrete local annotations.
- [x] #1227, PR #1231, Qew `0478ia76m`. Highlight standard set membership and insertion together.
- [x] #1228, PR #1232, Qew `0478iaeea`. Suggest Eq for simple public derives.
- [x] #1229, PR #1236, Qew `0478iz8br`. Check unsigned power-of-two expressions.
- [x] #1230, PR #1237, Qew `0478izg1u`. Check literal newline splits on trimmed strings.
- [x] #1234, PR #1238, Qew `0478j625m`. Compare standard mutex payloads and atomic suggestions.
- [x] #1235, PR #1239, Qew `0478j6j64`. Classify same, reused and unrelated written let bindings.
- [x] #1240, PR #1245, Qew `0478k4jbg`. Check full-range borrows and reborrows.
- [x] #1241, PR #1246, Qew `0478k4s45`. Detect record reconstruction from one local.
- [x] #1242, PR #1247, Qew `0478k4zh3`. Recognize signed conversion bounds.
- [x] #1243, PR #1248, Qew `0478kwh0s`. Check pointer casts from named references and tuple fields.
- [x] #1244, PR #1249, Qew `0478kwr0t`. Compare scalar floats with named literal constants.
- [x] #1250, PR #1252, Qew `0478nhb0i`. Compare impl argument positions with declared type parameters.
- [x] #1251, PR #1253, Qew `0478nhi4o`. Suggest String::new() for empty literal conversions.
- [x] #1254, PR #1256, Qew `0478odqb7`. Replace a collected local and its adjacent single use together.
- [x] #1255, PR #1257, Qew `0478odwgn`. Adjust borrowed Option receivers and mutable closure bindings.
- [x] #1258, PR #1261, Qew `0478pm8ck`. Check Copy obligations for cloned calls.
- [x] #1259, PR #1262, Qew `0478pme8r`. Preserve NonZero conversions and distinguish divisor fixes.
- [x] #1260, PR #1263, Qew `0478pmm1t`. Remove redundant clone suffixes from selected owned values.
- [x] #1265, PR #1267, Qew `0478qnt3m`. Check direct directory creation.
- [x] #1266, PR #1268, Qew `0478qnzgb`. Recognize decimal masks.
- [x] #1264, PR #1269, Qew `0478qnk30`. Resolve explicit dereference calls.
- [x] #1270, PR #1273, Qew `0478rieax`. Check matching unwrap and expect calls.
- [x] #1271, PR #1274, Qew `0478rimcd`. Check assertions on Result states.
- [x] #1272, PR #1275, Qew `0478rit6j`. Suggest direct error returns.
- [x] #1276, PR #1279, Qew `0478scx3e`. Check unused Peekable bindings.
- [x] #1277, PR #1280, Qew `0478sd43t`. Suggest empty iterators.
- [x] #1278, PR #1281, Qew `0478sdb28`. Check string slice conversions.
- [x] #1282, PR #1285, Qew `0478t5eeo`. Identify omitted default trait methods.
- [x] #1283, PR #1286, Qew `0478t5ogw`. Suggest match for ordered comparisons.
- [x] #1284, PR #1287, Qew `0478t5x9y`. Detect full drains of owned sequences.
- [x] #1288, PR #1293, Qew `0478u7q7r`. Check extended float byte conversions.
- [x] #1289, PR #1294, Qew `0478u7ygj`. Check floating point while conditions.
- [x] #1290, PR #1295, Qew `0478u854h`. Prefer elapsed for standard instants.
- [x] #1291, PR #1296, Qew `0478u8ced`. Report forgotten values needing drop.
- [x] #1292, PR #1296, Qew `0478uej96`. Preserve permitted byte-order alternatives.
- [x] #1297, PR #1300, Qew `0478vo86m`. Detect standard unimplemented and unreachable macros.
- [x] #1298, PR #1301, Qew `0478vogfw`. Check assertion messages outside tests.
- [x] #1299, PR #1302, Qew `0478voodx`. Identify panics inside Result functions.
- [x] #1303, PR #1306, Qew `0478wf21n`. Report written try expressions.
- [x] #1304, PR #1307, Qew `0478wf9cb`. Check default representation of unions with scalar and array fields.
- [x] #1305, PR #1308, Qew `0478wff9u`. Check untyped wildcard lets using initializer types.
- [x] #1309, PR #1312, Qew `0478x2q0x`. Suggest powers for literal XOR with a decimal exponent.
- [x] #1310, PR #1313, Qew `0478x2w2g`. Suggest byte literals for short ASCII conversions.
- [x] #1311, PR #1314, Qew `0478x338i`. Suggest generic parameters for direct public impl Trait inputs.
- [x] #1315, PR #1318, Qew `0478xreg5`. Check regular file predicates and direct negation.
- [x] #1316, PR #1319, Qew `0478xrn3e`. Simplify borrowed Option clones.
- [x] #1317, PR #1320, Qew `0478xrvet`. Report discarded Result conversions.
- [x] #1321, PR #1324, Qew `0478yht09`. Check mixed field visibility.
- [x] #1322, PR #1325, Qew `0478yi106`. Check exported exhaustive enums and structs.
- [x] #1323, PR #1326, Qew `0478yi8f8`. Check missing inline attributes on exported callables.
- [x] #1327, PR #1330, Qew `0478zcbcx`. Report each grouped unsafe alias.
- [x] #1328, PR #1331, Qew `0478zch02`. Suggest predicates on borrowed Options.
- [x] #1329, PR #1332, Qew `0478zcqg3`. Detect empty standard destructors.
- [x] #1333, PR #1336, Qew `047904xdk`. Suggest find_map on standard iterators.
- [x] #1334, PR #1337, Qew `047905424`. Replace literal character searches with matches.
- [x] #1335, PR #1338, Qew `047905c5q`. Remove rounding on whole float literals.
- [x] #1339, PR #1342, Qew `04790x709`. Check standard Rc and Mutex types.
- [x] #1340, PR #1343, Qew `04790xeg7`. Check visible Error declarations.
- [x] #1341, PR #1344, Qew `04790xm3p`. Check nested string references before Rust 1.82.
- [x] #1345, PR #1348, Qew `04791nbez`. Check guarded identity matches.
- [x] #1346, PR #1349, Qew `04791nh9h`. Compare borrowed operands directly.
- [x] #1347, PR #1350, Qew `04791nqc2`. Check vector and projected field swaps.
- [x] #1351, PR #1354, Qew `04792ij8k`. Simplify integer cast comparisons.
- [x] #1352, PR #1355, Qew `04792itgz`. Suggest lazy fallback calls.
- [x] #1353, PR #1356, Qew `04792j19y`. Suggest direct null constructors.
- [x] #1357, PR #1360, Qew `04793nb2v`. Compare decoded replacement literals.
- [x] #1358, PR #1361, Qew `04793nhf4`. Check ASCII predicates with local aliases.
- [x] #1359, PR #1362, Qew `04793npde`. Resolve local mapping closures.
- [x] #1363, PR #1366, Qew `04794cmew`. Check raw pointers in standard Arc constructors.
- [x] #1364, PR #1367, Qew `04794ctgu`. Simplify comparisons against a delimiter.
- [x] #1365, PR #1368, Qew `04794d07h`. Simplify qualified unit defaults.
- [x] #1369, PR #1372, Qew `047954r6b`. Resolve uses of underscore-prefixed items.
- [x] #1370, PR #1373, Qew `047954yb7`. Find unused underscore bindings without side effects.
- [x] #1371, PR #1374, Qew `0479555ef`. Remove redundant record rest patterns.
- [x] #1375, PR #1377, Qew `047966q8y`. Compare explicit vector and box allocators.
- [x] #1376, PR #1378, Qew `047966z5h`. Recognize indexed integer vector sums.
- [x] #1379, PR #1381, Qew `04797fna7`. Match direct option_env diagnostics.
- [x] #1380, PR #1382, Qew `04797fw5e`. Validate forwarded option_env calls.
- [x] #1383, PR #1386, Qew `04798c501`. Remove rest tokens in fully bound structures.
- [x] #1385, PR #1387, Qew `04798cm7n`. Isolate the non-exhaustive record helper.
- [x] #1384, PR #1388, Qew `04798cd4c`. Name omitted accessible fields.
- [x] #1389, PR #1391, Qew `047994o7h`. Check iterator methods for borrowed IntoIterator support.
- [x] #1390, PR #1392, Qew `047994w71`. Check borrowed IntoIterator implementations for inherent methods.
- [x] #1393, PR #1395, Qew `0479a3d4p`. Report trait method name conflicts.
- [x] #1394, PR #1396, Qew `0479a3m65`. Suggest once for singleton iteration.
- [x] #1397, PR #1399, Qew `0479bh8dk`. Check strict float comparisons.
- [x] #1398, PR #1400, Qew `0479bhgac`. Identify pointer formatting.
- [x] #1401, PR #1403, Qew `0479cem2p`. Check refutable slice bindings.
- [x] #1402, PR #1404, Qew `0479cf04b`. Identify redundant safety comments.
- [x] #1405, PR #1407, Qew `0479ddp8h`. Check manual integer logarithms.
- [x] #1406, PR #1408, Qew `0479de1a1`. Check explicit Clone implementations on Copy types.
- [x] #1409, PR #1411, Qew `0479ecnax`. Check range loops over named arrays and tuple fields.
- [x] #1410, PR #1412, Qew `0479ed030`. Check conditional assignments following local declarations.
- [x] #1413, PR #1415, Qew `0479fko6h`. Check small boxed returns.
- [x] #1414, PR #1416, Qew `0479fkx4t`. Check reference bindings that add a reference.
- [x] #1417, PR #1419, Qew `0479gn82r`. Check active cell variants through associated constants.
- [x] #1418, PR #1420, Qew `0479gnhc6`. Check NonNull conversions through identity macros.
- [x] #1421, PR #1423, Qew `0479het8t`. Check large Copy arguments.
- [x] #1422, PR #1424, Qew `0479hf6bb`. Check wildcard Result arms that panic.
- [x] #1425, PR #1427, Qew `0479i21ae`. Check immediate pushes on PathBuf.
- [x] #1426, PR #1428, Qew `0479i297x`. Check fallible From implementations.
- [x] #1429, PR #1431, Qew `0479io44d`. Check potentially infinite iterator consumers.
- [x] #1430, PR #1432, Qew `0479iob67`. Check raw pointer casts that increase alignment.
- [x] #1433, PR #1435, Qew `0479j7wak`. Check iterator method return types.
- [x] #1434, PR #1436, Qew `0479j839s`. Check must_use on methods returning Self.
- [x] #1437, PR #1440, Qew `0479k331m`. Check byte counting with filter and count.
- [x] #1438, PR #1441, Qew `0479k3b3i`. Check formatted values collected into String.
- [x] #1439, PR #1442, Qew `0479k3jgq`. Check immutable ref patterns.
- [x] #1443, PR #1447, Qew `0479m173h`. Suggest filter_map for Option-returning callbacks.
- [x] #1444, PR #1448, Qew `0479m1e98`. Collect owned strings directly before an empty join.
- [x] #1445, PR #1449, Qew `0479m1m7q`. Detect rooted literals passed to PathBuf push.
- [x] #1446, PR #1449, Qew `0479mkg32`. Protect grouped collect edits and skip custom joins.
- [x] #1450, PR #1452, Qew `0479mxm6z`. Check debug placeholders in print and write macros.
- [x] #1451, PR #1453, Qew `0479mxt3v`. Check direct file reads into buffers.
- [x] #1454, PR #1456, Qew `0479nicgu`. Check equal length and capacity in raw constructors.
- [x] #1455, PR #1457, Qew `0479nijed`. Check functions mapping Option arguments.
- [x] #1458, PR #1460, Qew `0479o5w2h`. Check borrowed boxed Any coercions.
- [x] #1459, PR #1461, Qew `0479o648r`. Check unsequenced reads alongside writes.
- [x] #1462, PR #1464, Qew `0479p31e6`. Check temporary lock guards in match scrutinees.
- [x] #1463, PR #1465, Qew `0479p391v`. Check references to empty enums.
- [x] #1466, PR #1468, Qew `0479ps2db`. Check hashers on public function parameters.
- [x] #1467, PR #1469, Qew `0479psa47`. Check omitted Debug fields.
- [x] #1470, PR #1472, Qew `0479qui3y`. Check mutex guard lifetimes.
- [x] #1471, PR #1473, Qew `0479qur2u`. Check transmutes between unordered structs.
- [x] #1474, PR #1476, Qew `0479rom2m`. Check generic error size bounds.
- [x] #1475, PR #1477, Qew `0479rot9f`. Check decimal precision in standard macros.
- [x] #1478, PR #1480, Qew `0479sh6gp`. Check str clone_into suggestions.
- [x] #1479, PR #1481, Qew `0479shegu`. Check mutable references in async debug prints.
- [x] #1482, PR #1484, Qew `0479tdc0f`. Check repeated field receivers.
- [x] #1483, PR #1485, Qew `0479tdj32`. Check integer initializer edits.
- [x] #1486, PR #1488, Qew `0479u5a2y`. Check forwarded format calls.
- [x] #1487, PR #1489, Qew `0479u5ifm`. Check forwarded vector uses.
- [x] #1490, PR #1492, Qew `0479v8116`. Check collect followed by pushes and iteration.
- [x] #1491, PR #1493, Qew `0479v8907`. Check owned conversions on borrowed temporaries.
- [x] #1494, PR #1496, Qew `0479w5909`. Check discarded union literals.
- [x] #1495, PR #1497, Qew `0479w5i84`. Check nested breaks in labelled values.
- [x] #1498, PR #1500, Qew `0479xce7t`. Check const eligibility for extern functions.
- [x] #1499, PR #1501, Qew `0479xcn2z`. Check const eligibility for inherent constructors.
- [x] #1502, PR #1504, Qew `0479y0425`. Check unused parameters in range maps.
- [x] #1503, PR #1505, Qew `0479y0c0g`. Check repeated bounds across declarations.
- [x] #1506, PR #1508, Qew `0479yuo2t`. Check discarded unit assignments.
- [x] #1507, PR #1509, Qew `0479yuvcv`. Check intervals in logical chains.
- [x] #1510, PR #1512, Qew `0479zuwgc`. Simplify negated boolean pairs.
- [x] #1511, PR #1513, Qew `0479zv40s`. Check borrowed iteration on local containers.
- [x] #1514, PR #1516, Qew `047a12kdt`. Resolve private ancestor glob imports.
- [x] #1515, PR #1517, Qew `047a12sb5`. Check extended floating remainder.
- [x] #1518, PR #1520, Qew `047a22a4h`. Detect functions with one path use.
- [x] #1519, PR #1521, Qew `047a22h74`. Remove redundant unit semicolons.
- [x] #1522, PR #1524, Qew `047a30edh`. Flag identifiers outside the default script policy.
- [x] #1523, PR #1525, Qew `047a30n5c`. Suggest new for zero-capacity constructors.
- [x] #1526, PR #1528, Qew `047a3twaa`. Recognize nested divergent fallbacks.
- [x] #1527, PR #1529, Qew `047a3u30e`. Identify eager map lookups.
- [x] #1530, PR #1532, Qew `047a4jy7d`. Inspect active must-use payloads on unit functions.
- [x] #1531, PR #1533, Qew `047a4k4ak`. Check opaque constructor bounds.
- [x] #1534, PR #1536, Qew `047a58pa5`. Check direct panic arguments.
- [x] #1535, PR #1537, Qew `047a58w4b`. Inspect inherited and aliased length APIs.
- [x] #1538, PR #1540, Qew `047a65f5d`. Detect temporary guards in match assignments.
- [x] #1539, PR #1541, Qew `047a65nas`. Generalize hashers in trait implementations.
- [x] #1542, PR #1544, Qew `047a6we7x`. Suggest const for borrowed array identities.
- [x] #1543, PR #1545, Qew `047a6wmg5`. Preserve lazy Option fallbacks.
- [x] #1546, PR #1548, Qew `047a7q0ez`. Detect written inline modules.
- [x] #1547, PR #1549, Qew `047a7q77p`. Suggest explicit unit patterns for wildcard lets.
- [x] #1550, PR #1552, Qew `047a8ee4f`. Suggest indexing for get followed by unwrap.
- [x] #1551, PR #1553, Qew `047a8engh`. Suggest Option of a reference in private signatures.
- [x] #1554, PR #1556, Qew `047a94xdx`. Prefer core for selected standard type paths.
- [x] #1555, PR #1557, Qew `047a9542r`. Prefer alloc for selected standard type paths.
- [x] #1558, PR #1560, Qew `047a9uhex`. Suggest clone_from through Box.
- [x] #1559, PR #1561, Qew `047a9up2w`. Find unused mutable parameters in awaited blocks.
- [x] #1562, PR #1563, Qew `047ab6kf3`. Resolve direct dbg arguments in standard print macros.
- [x] #1564, PR #1566, Qew `047abwk5p`. Count standard literal assembly.
- [x] #1565, PR #1567, Qew `047abwtf9`. Count macro arguments by written unsafe operation.
- [x] #1568, PR #1570, Qew `047ad3ogc`. Count local template operations by invocation.
- [x] #1569, PR #1571, Qew `047ad3vdg`. Distinguish raw union projections from reads.
- [x] #1572, PR #1574, Qew `047adqqcx`. Reuse initialized strings for formatted clones.
- [x] #1573, PR #1575, Qew `047adqy2o`. Delay literal string allocation in Option fallbacks.
- [x] #1576, PR #1583, Qew `047aemma6`. Detect write-only Vec reassignment.
- [x] #1577, PR #1584, Qew `047aemu81`. Preserve unsafe blocks in lazy Option edits.
- [x] #1585, PR #1587, Qew `047afim7o`. Recognize const constructors moving one parameter.
- [x] #1586, PR #1588, Qew `047afis65`. Replace immediate queries on collected Vec wrappers.
- [x] #1589, Qew `047ag0o2j`. Attribute message-only annotations and skip continuation notes.
- [x] #1590, Qew `047agb6b9`. Schedule eight independent checks in the combined gate.
- [x] #1591, Qew `047aggag5`. Exclude borrowed slices and verify iterator edits.
- [x] #1593, PR #1595, Qew `047ah3u44`. Detect tests outside cfg(test) scopes.
- [x] #1594, PR #1596, Qew `047ah4143`. Choose equality or matches for single-value let patterns.
- [x] #1597, PR #1599, Qew `047ahxa71`. Resolve standard paths under written MSRV overrides.
- [x] #1598, PR #1600, Qew `047ahxic8`. Check runtime and const method stability.
- [x] #1601, PR #1602, Qew `047aia1g5`. Preserve written patch versions.
- [x] #1603, PR #1605, Qew `047aiuudp`. Map MSRV diagnostics to written assertion operands and local templates.
- [x] #1604, PR #1606, Qew `047aiv19e`. Check const calls through local function items.
- [x] #1607, PR #1609, Qew `047ajjpey`. Detect temporary guards in selected if let and while let conditions.
- [x] #1608, PR #1610, Qew `047ajjw0j`. Check returned guard fields and awaited guard dereferences.
- [x] #1611, PR #1613, Qew `047akc043`. Detect named floating-point constants in direct equality assertions.
- [x] #1612, PR #1614, Qew `047akc8ab`. Check comparisons of named floating-point arrays.
- [x] #1580, PR #1615, Qew `047aewn44`. Verify same-target native lint ABI v1 against independent fixture libraries.
- [x] #1579, PRs #1616 and #1618, Qew `047aewnaq`. Admit trusted libraries and run selected rules in Whippy.
- [x] #1582, Qew `047aewney`. Share semantic requests and bound native plan and finding caches. Verify branches, plugin restarts and eviction.

## Result branches and floating-point expressions

- [x] #1216, PR #1219, Qew `0478gv56x`. Compare simple Ok arithmetic with an ignored error.
- [x] #1217, PR #1222, Qew `0478h7ufu`. Check positive and negative floating absolute values.
- [x] #1218, PR #1225, Qew `0478h814a`. Check written degree and radian conversions.
- [x] #1220, PR #1223, Qew `0478hfvf7`. Compare insufficient length assertions before literal slice indexing.
- [x] #1221, PR #1224, Qew `0478hmzat`. Count raw struct field address operations.

## Concrete return types, sets and derives

- [ ] #1226, Qew `0478i8ke3`. Detect redundant annotations on literals and concrete calls.
- [ ] #1227, Qew `0478ia76m`. Pair standard set membership and insertion.
- [ ] #1228, Qew `0478iaeea`. Check public PartialEq derives on simple fields.

## Collection use, array lengths and child processes

- [x] #1194, PR #1202, Qew `0478cw65p`. Report simple write-only standard collections.
- [x] #1198, PR #1201, Qew `0478d9d8x`. Suggest let bindings for direct and block-wrapped array lengths.
- [x] #1199, PR #1209, Qew `0478di8b5`. Resolve local atomic fields in collection keys.
- [x] #1200, PR #1208, Qew `0478dif5h`. Check waits on both branches after spawning a child.
- [x] #1203, PR #1207, Qew `0478ejm1u`. Restore exhaustive arithmetic fixtures.
- [x] #1206, PR #1209, Qew `0478fawb7`. Preserve IO and child candidates independently.
- [x] #1204, PR #1215, Qew `0478en0g6`. Resolve large errors through aliases and explicit Ok expressions.
- [x] #1205, PR #1212, Qew `0478en7de`. Check borrowed string literals in Path::join.
- [x] #1210, PR #1213, Qew `0478fo1fn`. Check panic and complete branch exits.
- [x] #1211, PR #1214, Qew `0478fof79`. Suggest map_or for simple Option matches.

## Volatile access and lint groups

- [x] #1186, PR #1190, Qew `0478byy0k`. Enable needless_collect through nursery and explicit settings.
- [x] #1187, PR #1191, Qew `0478c1i7j`. Detect volatile access to concrete multi-field integer records.
- [x] #1188, PR #1195, Qew `0478ceq9f`. Select iter_cloned_collect through style.
- [x] #1189, PR #1196, Qew `0478cexeo`. Match default selectors on 68 declarations listing all.
- [x] #1192, PR #1197, Qew `0478cmxg9`. Detect volatile access to local multi-variant enums.

## Iterator filters and lifetime declarations

- [x] #1182, PR #1185, Qew `0478b3z11`. Check standard Option and Result predicates on iterator items.
- [x] #1183, PR #1184, Qew `0478b46h1`. Report short generic lifetime declarations at their complete token spans.

## Integer annotations and const functions

- [x] #1178, PR #1180, Qew `0478a0s51`. Check every resolved integer use before changing a local annotation.
- [x] #1179, PR #1181, Qew `0478a0z01`. Insert const for selected free functions and honor Rust version settings.

## Iterator arguments and Option branches

- [x] #1174, PR #1176, Qew `04788xw62`. Resolve standard IntoIterator parameters and remove direct collect suffixes.
- [x] #1175, PR #1177, Qew `04788y3ds`. Compare typed Option branches and exact map_or review edits.

## Field projections and nested exits

- [x] #1168, PR #1173, Qew `04787xrf3`. Resolve local underscore field accesses including writes and filter marker fields.
- [x] #1169, PR #1172, Qew `04787y003`. Follow plain nested blocks ending in explicit exits.
- [x] #1171, PR #1173, Qew `04788j49d`. Restore exhaustive tuple evidence handling in three test fixtures.

## Written conversions and impl partitions

- [x] #1162, PR #1165, Qew `04786gv0m`. Compare repeated local impls, generic bounds, suppressions and test partitions.
- [x] #1163, PR #1166, Qew `04786h3av`. Verify typed direct projections and single-use tuple and array destructuring.
- [x] #1164, PR #1167, Qew `04786knes`. Select test targets for explicit test cfg in both UI generators.

## Midpoint arithmetic and literal format arguments

- [x] #1159, PR #1160, Qew `04784szax`. Compare 13 written midpoint spans and machine edits with pinned Clippy.
- [x] #1158, PR #1161, Qew `04784tf6f`. Compare 13 formatting warnings and all 16 primary spans.

## Written method diagnostics

- [x] #1153, PR #1155, Qew `04783aube`. Match literal raw-pointer offsets and exact machine edits.
- [x] #1154, PR #1156, Qew `04783b2go`. Match written case-sensitive extension comparisons and MSRV-sensitive edits.
- [x] #1152, PR #1157, Qew `04783bag2`. Match written standard Iterator for_each calls and applicable loop edits.

## Written arithmetic coverage

- [x] #1148, PR #1150, Qew `047823oba`. Match 17 primitive float arithmetic diagnostics.
- [x] #1149, PR #1151, Qew `047823wan`. Match 11 written integer division and remainder diagnostics.

## Inline bounds and mutable reference chains

- [x] #1144, PR #1146, Qew `047807025`. Match written function inline bounds and their machine edits.
- [x] #1145, PR #1147, Qew `047808bg2`. Match repeated written mutable borrows and references.

## Scoped struct field visibility and Copy iterators

- [x] #1131, PR #1133, Qew `0477vvz4r`. Match scoped visibility spans on written named and tuple struct fields.
- [x] #1132, PR #1134, Qew `0477vw83p`. Resolve standard Iterator implementations for concrete local Copy types.

## Empty enums, assertion operands and dormant items

- [x] #1126, PR #1127, Qew `0477uyz23`. Match written empty enum diagnostics and verify served variant edits.
- [x] #1125, PR #1128, Qew `0477uyrab`. Match runtime method inequalities and their paired edits, preserving constant operand exclusions.
- [x] #1136, PR #1140, Qew `0477xvc3g`. Land exact multiline nested-if edit parts.
- [x] #1137, PR #1141, Qew `0477xvj8u`. Land edits for resolved integer identity products.
- [x] #1138, PR #1142, Qew `0477y1ue2`. Prove direct IntoIterator receiver adjustments, including block-local implementations.
- [x] #1139, PR #1143, Qew `0477z7z89`. Land the exhaustive dormant query fixtures.
- [x] #1121, PR #1135, Qew `0477tt2g4`. Prove dormant tuple structs and inherent methods with resolved reachability.
- [x] #1129, PR #1130, Qew `0477vk2d7`. Update the mode-reply unit fixture for the existing builtin type question.

## Documentation fixes, borrowed trait impl lifetimes and Cargo feature selection

- [x] #1120, PR #1122, Qew `0477szgdj`. Match indentation edits for written lazy list continuations.
- [x] #1119, PR #1123, Qew `0477swe28`. Match borrowed trait implementation lifetime diagnostics and paired deletions.
- [x] #1112, PR #1124, Qew `0477qn40z`. Honor `--no-default-features` in cold, cached and served scans.
- [x] Compare memchr in both feature modes, run the focused controls and pinned replay, then verify the union gate.

## Memchr diagnostics and resolved Box conversions

- [x] #1111, PR #1116, Qew `0477qis7q`. Report consecutive lazy list continuations in line and block documentation.
- [x] #1113, PR #1117, Qew `0477qsg08`. Honor the enum Default minimum Rust version.
- [x] #1110, PR #1118, Qew `0477pxkdj`. Resolve both direct calls to standard `NonNull::new_unchecked` and `Box::into_raw`, including aliases. Compare the pinned driver and both Whippy profiles with warn, deny, allow, custom outer and inner identities, and served edits using `python3 scripts/check-nonnull-unchecked-on-box-ptr.py`.

## Semver integration-test comparison

- [x] #1108, PR #1114, Qew `0477pon73`. Report inner cfg diagnostics on loaded test modules and skip disabled bodies.
- [x] #1109, PR #1115, Qew `0477pon4f`. Detect direct standard assert and debug_assert equality comparisons with typed Debug, raw-pointer, byte-buffer, const and message guards, and match both machine-applicable edits.
- [x] Compare exact semver 1.0.28 test sites, focused controls, served repairs and reversals, replay and the default gate.

## Standard function references and c_void returns

- [x] #1076, PR #1082, Qew `0477hb41n`. Compare pointer formatting of function item references with both pinned drivers.
- [x] #1079, PR #1083, Qew `0477hyf9n`. Check direct standard c_void return types in written signatures.
- [x] Verify the full diagnostic spans, served edits, ordinary replay and default gate.

## Verified suggested edits on arrayvec

- [x] #1080, PR #1086, Qew `0477i9850`. Match the complete manual_slice_fill edit and its applicability.
- [x] #1081, PR #1087, Qew `0477idh0y`. Match the canonical PartialOrd body edit on a resolved Ord implementation.
- [x] #1085, PR #1089, Qew `0477j6w92`. Match the Copy clone_from deletion.
- [x] #1084, PR #1097, Qew `0477j9jb5`. Match the verified while-let header replacement.

## Direct formatting and closure diagnostics

- [x] #1088, PR #1094, Qew `0477katdw`. Match direct standard format allocations appended to String.
- [x] #1090, PR #1095, Qew `0477kb1g5`. Match returning Option and Result and_then closures.

- [x] #1093, PR #1096, Qew `0477mbaeg`. Verify written type evidence in the mode cache protocol.

## Explicit iteration and Option branch diagnostics

- [x] #1091, PR #1104, Qew `0477kuodv`. Match explicit iter and iter_mut over standard containers.
- [x] #1092, PR #1103, Qew `0477kuv3a`. Match written if expressions that construct Some or None.

- [x] #1098, PR #1102, Qew `0477n9z49`. Match written iteration over standard hash types.

## Semver library comparison

- [x] #1099, PR #1105, Qew `0477noh88`. Apply package and scoped MSRV to manual_div_ceil.
- [x] #1100, PR #1106, Qew `0477nrney`. Recognize Cargo's bare docsrs configuration.
- [x] #1101, PR #1107, Qew `0477nrue1`. Skip item declarations before selecting unreachable statements.

## Function item casts and borrowed iteration

- [x] #1072, PR #1077, Qew `0477g8ibg`. Match complete spans of direct resolved function item casts to primitive integers.
- [x] #1075, PR #1078, Qew `0477h3uej`. Recover the four standard slice and path receiver warnings.
- [x] Verify driver controls, served edits, the ordinary replay and the default gate.

## Compiler iteration and formatting diagnostics

- [x] #1068, PR #1073, Qew `0477f8f8r`. Compare direct owned array and boxed-slice iteration across all four editions.
- [x] #1071, PR #1074, Qew `0477g2t4t`. Check named format values addressed by position.
- [x] Verify both pinned drivers, served edits, the ordinary replay and the default gate.

## Marked formatting wrappers and live boxed places

- [x] #1066, PR #1070, Qew `0477eu87q`. Recover three written formatting arguments and named captures through marked wrappers.
- [x] #1067, PR #1069, Qew `0477eug5i`. Recover four live boxed assignment sites.
- [x] Verify the joined changes against original driver controls, focused Rust tests, the pinned replay and the default gate.

## Zero-repeat vectors and wrapped boolean guards

- [x] #1062, PR #1064, Qew `0477dc9d7`. Recover four standard vec repeat starts.
- [x] #1063, PR #1065, Qew `0477dch44`. Recover four wrapped boolean guard starts.
- [x] Verify original controls, the ordinary replay and wrapped guards against pinned nagz.

## Never-returning calls and matching unchecked siblings

- [x] #1058, PR #1060, Qew `0477brq0g`. Check direct never-returning short-circuit operands and recover three pinned starts.
- [x] #1059, PR #1061, Qew `0477bs76s`. Check same-impl unchecked siblings and recover three pinned starts.
- [x] Verify original driver controls, focused tests, and the ordinary replay on the union.

## Inferred cast targets and standard as_ptr casts

- [x] #1055, PR #1056, Qew `0477ahodm`. Check two written inferred cast target forms and recover six pinned starts.
- [x] #1054, PR #1057, Qew `0477ahx0g`. Check standard const-returning as_ptr methods cast to mutable pointers and recover two pinned starts.
- [x] Verify both deliveries together with original driver controls, focused tests and the ordinary replay.

## Macro divisors, discarded child handles and reserved module names

- [x] #1047, PR #1051, Qew `04777at34`. Check a same-file literal divisor macro.
- [x] #1049, PR #1052, Qew `04777y0d1`. Check discarded calls returning a standard Child.
- [x] #1050, PR #1053, Qew `04778a4by`. Check reserved out-of-line module names at crate roots.
- [x] Run the original driver controls and the full ordinary replay on the union.

## Typed operator references

- [x] #1046, PR #1048, Qew `04776tgap`. Check three written right shared borrow cases.

## Explicit closure error layouts

- [x] #1043, PR #1045, Qew `04776ev5s`. Check explicitly typed closure returns.

## Dynamic format counts, shared divisors and strings

- [x] #1038, PR #1042, Qew `04775iygm`. Check unsigned division through a shared reference.
- [x] #1039, PR #1041, Qew `04775iy0u`. Check borrowed dynamic formatting counts.
- [x] #1040, PR #1044, Qew `04775iyey`. Track emptiness through immutable local string initializers.

## Getter, documentation, macro and compiler warnings

- [x] #1026, PR #1033, Qew `04773gb79`. Check getters through one standard dereference.
- [x] #1027, PR #1037, Qew `04773gbbk`. Check written macro parentheses and invocation counts.
- [x] #1028, PR #1034, Qew `04773gbaa`. Map footnotes across written doc attributes.
- [x] #1029, PR #1035, Qew `04773kf99`. Check standard Drop constraints and trait objects.
- [x] #1030, PR #1036, Qew `04773kfet`. Check comparisons with primitive NaN constants.
- [x] #1031, PR #1032, Qew `04773xq6d`. Pin three additional live compiler warnings.

## Array fills, byte lengths, callbacks and declarations

- [x] #1010, PR #1021, Qew `04771m7bg`. Recognize complete array fill loops and stable values from Rust 1.50.
- [x] #1011, PR #1018, Qew `04771m7ek`. Check string byte lengths in standard println arguments and on concrete String receivers.
- [x] #1012, PR #1016, Qew `04771m70f`. Share temporary and tuple forwarding checks between Result and Option.
- [x] #1013, PR #1020, Qew `04771m7bz`. Resolve repeated Vec pushes from immutable bindings and named integers.
- [x] #1014, PR #1017, Qew `04771pw72`. Report omitted ABIs on functions, function pointers and extern blocks.
- [x] #1015, PR #1019, Qew `04771pwap`. Check leading where clauses in associated type definitions.
- [x] #1022, PR #1023, Qew `04772qj1p`. Pin four more compiler warnings in the live comparison.
- [x] #1024, PR #1025, Qew `047737jbx`. Compare arrayvec library and test diagnostics separately.

## Iterator callbacks, chunk sizes and built-in warnings

- [x] #996, PR #1007, Qew `0476zy51z`. Check matching collection elements and start the diagnostic at the end of the receiver.
- [x] #997, PR #1008, Qew `0476zy560`. Check identity callbacks with panic paths, shared fields and direct returns.
- [x] #998, PR #1004, Qew `0476zy55z`. Resolve identity callbacks and tuple forwarding for Option map_or_else.
- [x] #999, PR #1009, Qew `0476zy54s`. Recognize const chunk sizes including local const functions.
- [x] #1000, PR #1005, Qew `047706e4f`. Report the innermost written double negation.
- [x] #1001, PR #1006, Qew `047706edj`. Check async methods of public traits in reachable inline modules.
- [x] #1002, PR #1003, Qew `04770b49i`. Require both overlapping diagnostics in live comparisons.

## Drains, clones, mutable borrows, must-use attributes and pointer casts

- [x] #981, PR #993, Qew `0476y9jez`. Check discarded drains of entire standard collections.
- [x] #982, PR #994, Qew `0476y9j82`. Resolve clone calls on reference-counted pointers.
- [x] #983, PR #990, Qew `0476y9jj2`. Check unnecessary mutable borrows on typed method parameters.
- [x] #984, PR #989, Qew `0476y9jjj`. Recognize active must-use attributes and infallible ControlFlow payloads.
- [x] #985, PR #995, Qew `0476y9jq9`. Check raw pointer constness changes at MSRV 1.65 with matching pointees and no erased lifetimes.
- [x] #986, PR #988, Qew `0476yhc4n`. Link current inventories and distinguish historical measurements.
- [x] #987, PR #988, Qew `0476yme1f`. Restore three independent driver controls to the combined gate.
- [x] #991, PR #992, Qew `0476yy2gd`. Restore the nonzero Empty pointer fixture alongside the zero case.

## Boolean chains, formatting, slices, clones and casts

- [x] #967, PR #975, Qew `0476vj2ch`. Check comparison receivers and lazy fallbacks on Boolean chains.
- [x] #974, PR #976, Qew `0476wd70b`. Check Boolean receivers before method adjustments.
- [x] #970, PR #980, Qew `0476vsvd4`. Recognize marked local formatting wrappers.
- [x] #971, PR #977, Qew `0476vt75d`. Check Option conversions to empty or singleton slices.
- [x] #972, PR #979, Qew `0476vth6v`. Check clones before read-only iterator callbacks.
- [x] #973, PR #978, Qew `0476vwm86`. Add the opt-in function-to-integer cast restriction.

## Function casts, identity maps and arithmetic

- [x] #955, PR #963, Qew `0476ta18k`. Resolve direct function casts to wide and truncating integer types.
- [x] #956, PR #964, Qew `0476tae1i`. Check field identity for reconstructed records and tuple structs.
- [x] #961, PR #966, Qew `0476uv906`. Recognize absolute differences of literals, repeated sums, durations and references.
- [x] #962, PR #968, Qew `0476uvr0g`. Check 128-bit saturation bounds and unsigned subtraction defaults.
- [x] #965, PR #969, Qew `0476v7taf`. Dispatch identity checks for standard Result error mappings.

## Async I/O, borrows, constants and assignments

- [x] #941, PR #954, Qew `0476q4t3d`. Resolve discarded futures and Tokio I/O amounts.
- [x] #944, PR #957, Qew `0476r5n3a`. Check temporary String arguments with standard AsRef bounds.
- [x] #945, PR #958, Qew `0476r9g7m`. Detect active Cell constructors in associated constants.
- [x] #947, PR #959, Qew `0476rmkdu`. Verify standard Add and AddAssign implementations.
- [x] #952, PR #960, Qew `0476srt4z`. Distinguish String addition and self-assignment.

## Unsafe operations, loop returns, clone assignments and unwraps

- [x] #938, PR #946, Qew `0476pmreb`. Count resolved operations in
  written unsafe blocks and distinguish nested unsafe scopes.
- [x] #943, PR #948, Qew `0476qwt0b`. Match five valued breaks
  targeting tail loops, including a labeled outer loop.
- [x] #937, PR #949, Qew `0476pk3ft`. Check direct clone assignments
  with explicit clone_from support and independent sources.
- [x] #940, PR #950, Qew `0476pza0f`. Check panicking unwraps in
  standard formatting arguments on immutable locals.

## Written trait bounds and implicit returns

- [x] #931, PR #939, Qew `0476od324`. Check eight repeated bounds in
  individual lists and exclude distinct callable signatures.
- [x] #936, PR #942, Qew `0476pbkeo`. Check 16 function and closure
  tail sites, including branches and awaits. Verify the unresolved
  type gap and compare repairs and reversals in both profiles.

## Shared buffers, time subtraction, references and visibility

- [x] #925, PR #932, Qew `0476n7ubi`. Match nine Rc and nine Arc sites
  and compare warning, denial, slice repair and reversal in both profiles.
- [x] #926, PR #933, Qew `0476n9i1a`. Check 18 time subtractions at
  16 distinct starts, both profiles and unresolved operands.
- [x] #930, PR #934, Qew `0476o0mbh`. Check unused references, raw names,
  shared Vec reads and independent changes to both parameter kinds.
- [x] #929, PR #935, Qew `0476nuv75`. Check inline module visibility,
  local glob imports and re-export changes in both profiles.
- [x] Verify the combined replay against 8,448 prior matches and run
  `sh scripts/gate.sh`.

## Local reads and eager fallbacks (PRs #927 and #928)

- [x] #921, Qew `0476knkfw`. Compare 13 local reads, 12 after repair
  and 13 after reversal in both profiles with Rust 1.100.
- [x] #922, Qew `0476kufdd`. Compare 17 eager calls at warn and deny,
  a lazy fallback edit and reversal in both profiles.
- [x] Retain 8,422 previous matches, recover the ten and 14 specified
  sites and verify the combined gate.

## Trailing commas in println calls (#920, PR #924, Qew `0476kkh1z`)

- [x] Compare seven original starts, six after repair and seven after
  reversal in both profiles with Rust 1.100.
- [x] Verify all 20 pinned starts, horizontal spacing, line breaks,
  shadowing, qualified paths and nested concatenation.
- [x] Verify the combined replay with PR #923 and run `sh scripts/gate.sh`.

## Debug assertion mutable calls (#914, PR #923, Qew `0476ive2j`)

- [x] Match all 28 pinned primary starts in
  `ui/debug_assert_with_mut_call.rs`, with no lost ordinary UI matches,
  extras, duplicates, failures or severity differences.
- [x] Compare explicit borrows, mutable locals, mutable receivers, nested
  calls and closure bodies against Rust 1.100 Clippy at warn and deny in both
  profiles. Require silence for shared-only calls, indexing, format-only
  mutations, shadowed macros and calls outside assertions. Report unresolved
  answers separately.
- [x] Repair a mutable receiver call and revert it, comparing every served
  report with clean output in both profiles.
- [x] Regenerate coverage and run `sh scripts/gate.sh`.

## Implicit reference patterns (#913, PR #919, Qew `0476i7358`)

- [x] Compare written patterns with Rust 1.100 in both profiles using
  `python3 scripts/check-pattern-type-mismatch.py`. Check suppression,
  unresolved types and the served repair and reversal.
- [x] Verify 29 written starts across the five pattern fixtures. The
  for-loop and two local macro sites in `syntax.rs` remain uncovered.
- [x] Compare the full replay with the 8,345 previous matches and verify
  regenerated coverage with `sh scripts/gate.sh`.

## Lint controls and ordinary replay (#915–#918)

- [x] #907, Qew `0476g8z5y`, PR #915. Check private inherent async
  methods with both pinned drivers and preserve native trait-only behavior.
- [x] #909, Qew `0476heobs`, PR #916. Compare fallible conversions
  with identical input and success types, including generic calls.
- [x] #910, Qew `0476hfacj`, PR #917. Check mutable Vec parameters,
  including shared forwarding, mutation, escape and unresolved uses.
- [x] #908, Qew `0476heydo`, PR #918. Distinguish a written prefix
  with one crossed field from ambiguous and parenthesized alternatives.
- [x] Reconcile the combined replay with all 8,319 previous matches,
  regenerate the coverage tables and run `sh scripts/gate.sh`.

## Syn private body edit (#549, PR #806, Qew `0473x65b6`)

- [x] Verify the scanner and worker built at `671e50ac` and the published
  Syn 3.0.10 revision and lock digest. The helper tests pass with
  `python3 -m unittest discover -s scripts -p test_benchmark_syn_edits.py`.
- [x] Run the [three paired samples](syn-edits.md) sequentially and
  compare every report with the corresponding clean reference.
- [x] Recount the raw scanner frames, peak RSS and report bytes.
  Check that edited inputs actually trigger extraction.
- [x] Publish the measurements and verification commands with the
  input and tool digests, then verify the merged public tree.

## Combined lint verification (#801)

- [x] Reproduce 25 missing primary starts across #879 through #884.
- [x] Compare six opt-in diagnostics across edits with
  `python3 scripts/check-opt-in-edits.py "$NAGZ"`.
- [x] Recheck printed comparisons and borrowed Results on the release pair
  with `python3 scripts/check-printed-empty.py` and
  `python3 scripts/check-manual-ok-err.py`.
- [x] Check each PR against its original controls and verify the combined
  `python3 scripts/scan_ui.py --write` results against the frozen baseline.
- [x] Verify the public tree and record landing evidence for each Qew item.
  All 44 heads landed at `767d2104779d`.

## Eight additional opt-in rules (#899–#906)

Each PR carries its own control. The last column counts missing primary
starts on the first failing comparison against the release pair built at
`91308f43`. Run each command with the corresponding PR's control script.

| Issue | PR | Qew | Control | Missing |
| --- | --- | --- | --- | ---: |
| #891 | #899 | `0476d7e9r` | `python3 scripts/check-doc-broken-link.py` | 4 |
| #892 | #900 | `0476d7n47` | `python3 scripts/check-undocumented-unsafe-blocks.py` | 2 |
| #893 | #901 | `0476d7v6q` | `python3 scripts/check-enum-glob-use.py` | 3 |
| #894 | #902 | `0476d834c` | `python3 scripts/check-wildcard-imports.py` | 1 |
| #895 | #903 | `0476d8b3q` | `python3 scripts/check-unused-self.py` | 8 |
| #896 | #904 | `0476d8jb9` | `python3 scripts/check-unused-async-trait-impl.py` | 3 |
| #897 | #905 | `0476d8sap` | `python3 scripts/check-same-functions-in-if-condition.py` | 6 |
| #898 | #906 | `0476d906t` | `python3 scripts/check-elidable-lifetime-names.py` | 1 |

- [x] Reproduce the baseline misses and verify each pinned positive.
- [x] Compare clean scans and served edit reversals in both profiles.
- [x] Check the pinned binary comparisons and document differing results.
- [x] Recover the 25 required UI starts listed in the PRs and preserve the
  accepted replay from #801. Check for lost, extra and duplicate findings
  and changed severity with `python3 scripts/scan_ui.py --write`.
- [x] Verify the combined head, merge and record evidence per issue.
  All eight heads landed at `99934a65a337`.

## Test name suggestions

- [x] Compare six tentative `redundant_test_prefix` renames and four invalid
  suffixes against the driver with `python3 scripts/check-test-prefix.py`.
- [x] Compare all 205 frozen target records cold and warm. Ten edit parts
  match and the same 128 are missing.
- [x] Pass `sh scripts/gate.sh --full` for Qew `0472j6d6x` (#382) on #792.

## Strict workspace checks (#791)

- [x] Restore `cargo clippy --locked --workspace --all-targets -- -D warnings`.
  On dee2ec5d the same command with `--no-deps -p PACKAGE` in place of
  `--workspace` reports 85 distinct sites in whippy-resolved-rules, 81 in
  whippy-worker and six in whippy. Count each path, line, column and lint once.
- [x] Run release tests for all three packages and verify the saved ordinary
  UI records with `python3 scripts/scan_ui.py --verify`. Qew `0475xrd7f`.

## Generic borrow lookup

- [x] Skip file lookup for 100 ineligible calls and retain both eligible
  warnings. See [measurements](measurements.md#generic-borrow-lookup).
  Qew `0473duk1m` (#463).
- [x] Restore strict syntax checks with `sh scripts/gate.sh --clippy whippy-syntax-rules`.
  Qew `0475wqq9k` (#789).

## Selected UI verification

- [x] Share verified fixture preparation across three isolated scans in
  `python3 scripts/compare-ui.py --both`. Compare the [reports and timings](measurements.md#shared-selected-ui-preparation).
  Qew `0472a6379` (#365).

## Changed diagnostics

- [x] Compare Git base behavior with the pinned release on an original
  locked package. Record count growth, changed owners and added files.
  [Qew 047470u43](nagz-base.md).
- [x] Compare counts for written standard output macros on changed sources.
  Verify owner keys, exact emitted diagnostics, detached paths, and the
  served edit and reversal. [Qew 04747g7do](nagz-base.md).


## Breadth for large Rust projects

- [x] Compare standard entry defaults, String option fallbacks and a bare
  integer default block through edited and restored scans in #778.
  Run `python3 scripts/check-entry-defaults.py`. Qew `0475ry76f`.

- [x] Verify ordinary ownership diagnostics for borrowed HashSet removal keys,
  borrowed loop items, custom string conversions and the single opaque return.
  Qew `0474ik77v`, `0474iwne5`, `0474jdr2a` and `0474k0799`.
- [x] Verify all 27 pinned zero-sized map value diagnostics and reconcile
  the full integrated comparison. Qew `0474k7e33`.
- [x] Cover recursive structure and enum field names, honoring the pinned
  setting and MSRV. Qew `0474kp0dn`.
- [x] Verify constructor and associated-expression `use_self` diagnostics
  in both ordinary fixtures. Qew `0474m5m7u`.
- [x] Verify trait declaration `use_self` diagnostics while preserving
  concretely named trait slots. Qew `0474mhm6h`.
- [x] Check bounded index-only loops over one standard collection.
  Qew `0474mxg2v`.
- [x] Verify nested indexing in bounded loops, including diagonal access
  and quiet cross-row operations. Qew `0474nt523`.
- [x] Verify guarded standard matches invocations on Option::None.
  Qew `0474oc040`.
- [x] Verify written matches invocations for Boolean literals and other
  standard variant patterns. Qew `0474owi9a`.
- [x] Check a raw-pointer dereference and a nested let-chain guard in
  `python3 scripts/check-written-matches-pattern.py` in both profiles.
  Qew `04728bwgt` (#357).
- [x] Verify equivalent owned integer sort keys and direct unstable
  comparators. Qew `0474pjhd9`.
- [x] Verify copied integer projections and owned String sort keys. Qew `0474r0udi`.
- [x] Verify destructured sort comparator bindings. Qew `0474rhfao`.
- [x] Verify primitive arithmetic inside bool::then. Qew `0474rx62v`.
- [x] Verify guarded integer matches, clamp assignments and unsigned zero guards. Qew `0474sc2fc`.
- [x] Verify floating clamp constants and profile-specific equality. Qew `0474ssm85`.
- [x] Resolve direct supertraits and compare positional arguments in impl Trait bounds. Qew `0474tp647`.
- [x] Restore exhaustive evidence matches in rule test helpers. Qew `0474u8va1`.
- [x] Verify automatic UI replay cleanup and explicit retention. Qew `0474w6och`.
- [x] Clean temporary cache projects and copied binaries after each check. Qew `0474wyca5`.
- [x] Resolve integer range patterns in standard matches calls and invoked local macro arms. Qew `0474vjoao`.
- [x] Distinguish labeled loop exits from local block exits. Qew `0474wk59r`.
- [x] Check shared and mutable Option dereference mappings and their fixes. Qew `0474x6ud9`.
- [x] Match written signed abs casts and preserve necessary conversions. Qew `0474zefde`.
- [x] Check signed abs casts inside standard `assert_eq!` arguments. Qew `047509o43`.
- [ ] Recognize resolved non-const method operands in manual assertion equality checks, with const method and unsupported operand controls. Qew `0477uyrab` (#1125).
- [x] Verify Option map edits for if let, wildcards, references and destructuring. Qew `04751hc0h`.
- [x] Check unit-valued mappings against option_map_unit_fn levels. Qew `04751r87a`.
- [x] Preserve unsafe blocks in Option map edits. Qew `04751rh22`.
- [x] Check mapped block captures, vec expressions and nested coercions. Qew `04751rr3x`.
- [x] Check occupied and vacant map entry branches and their edits. Qew `04754mj8n`.
- [x] Preserve control flow in vacant map insertion fixes. Qew `047557de0`.
- [x] Diagnose non-Copy key reuse without unsafe entry edits. Qew `04755szgc`.
- [x] Move eligible if conditions into match guards. Qew `04756twdf`.
- [x] Check nested match fallbacks, guarded arms and reference patterns. Qew `04757rw2q`.
- [x] Preserve borrowed Option bindings in question_mark let-else edits. Qew `04758nkeg`.
- [x] Resolve explicit loop counters across shadowed bindings and iterator forms. Qew `047599x6a`.
- [x] Resolve shift operand widths and edits for manual_rotate. Qew `04759ygao`.
- [x] Check ASCII range patterns across assertions, const contexts and borrowed closures. Qew `0475aiicg`.
- [x] Resolve diverging expressions and nested transfers for never_loop. Qew `0475b3q1v`.
- [x] Resolve eager_transmute guards, constrained types and lazy edits. Qew `0475bu543`.
- [x] Resolve unnecessary_map_or predicates and preserve comparison edits. Qew `0475cmcb8`.
- [x] Compare swapped operands and renamed loop bindings in if_same_then_else. Qew `0475da100`.
- [x] Recognize direct and branch assignments in needless_late_init. Qew `0475dsv2j`.
- [x] Resolve legacy numeric constants and verify all pinned fixes. Qew `0475e7r9j`.
- [x] Resolve len_zero on custom receivers and verified macro constants. Qew `0475etofn`.
- [x] Resolve eager expect messages and preserve lazy panic edits. Qew `0475f9uaf`.
- [x] Resolve manual Option filters and preserve predicate edits. Qew `0475fpj2h`.
- [x] Resolve manual ASCII comparisons and preserve receiver borrowing. Qew `0475g4m3t`.
- [x] Resolve manual unwrap_or fallbacks on Option and Result. Qew `0475gimbs`.
- [x] Resolve the remaining question_mark sites in the primary UI file. Qew `0475h1f54`.
- [x] Resolve the remaining unnecessary_cast sites in the primary UI file. Qew `0475hqj2t`.
- [x] Resolve 13 checked unwrap gaps across four pinned inputs. Qew `0475ivqcx`.
- [x] Resolve 12 needless_borrow patterns and one trait receiver. Qew `0475jkudp`.
- [x] Resolve twelve eq_op diagnostics in standard assertion macros. Qew `0475k9i62`.
- [x] Require all 17 pinned diagnostics in the typed eq_op check. Qew `0475m9j6k`.
- [x] Resolve twelve iter_overeager_cloned diagnostics and edits. Qew `0475movgk`.
- [x] Resolve twelve manual_unwrap_or_default sites in two inputs. Qew `0475mwveu`.
- [x] Resolve twelve option_map_unit_fn diagnostics and suggestions. Qew `0475nabac`.
- [x] Resolve eleven iter_out_of_bounds warnings for skip and take. Qew `0475ntd75`.
- [x] Resolve eleven min_max warnings on reversed bounds. Qew `0475o8a77`.
- [x] Resolve eleven wrong_self_convention warnings for by-value receivers. Qew `0475opj2t`.
- [x] Resolve eleven transmute_ptr_to_ref diagnostics on pointer wrappers. Qew `0475p6020`.
- [x] Resolve ten impossible_comparisons warnings across ordered bounds. Qew `0475pmp5a`.
- [x] Resolve ten deref_addrof warnings and edits on repeat arrays and projected borrows. Qew `0475qkv0k`.
- [x] Resolve ten needless_nonzero_get operator warnings and edits. Qew `0475qvc47`.
- [x] Resolve nine written manual_slice_size_calculation warnings and edits. Qew `0475r76f3`.
- [x] Resolve ten field_reassign_with_default warnings. Qew `0475rm4g1`.
- [ ] Resolve ten unwrap_or_default warnings and edits. Qew `0475ry76f`.

- [x] Compare common written match arm tails with shared binding and
  drop-order evidence. Check the four pinned ordinary sites and validate
  both selected profiles. Qew `0474bcv0m`.

- [x] Resolve the active private enum payload in borrowed imported
  constants. Check frozen variants and served dependency reversal.
  Qew `0474b50e4`.

- [x] Recover the overloaded Index receiver borrow at 173:18. Preserve
  builtin indexing results and compare served edits. Qew `0474axp3p`.

- [x] Recover six active constant product borrows across direct and
  projected uses. Check separate source files and frozen siblings.
  Qew `0474a455d`.

- [x] Recover two borrows of selected trait constant values, preserving
  frozen overrides and checking served edits and both selected profiles.
  Qew `04749b292`.

- [x] Recover 18 written borrows of definitely interior-mutable constants.
  Check both selected profiles, the ordinary replay and served edits.
  Qew `04748xbfj`.

- [x] Resolve typed queries for shared modules by binary target. Preserve
  ambiguity within a target and verify cache hits and served edit reversal
  in `scripts/check-shared-source-ownership.py`. [Qew 047451nf1](https://github.com/foundlings/whippy/issues/583).
- [x] Recover the 16 written equal-operand cases and resolve the pinned
  expectation. Verify both selected profiles in Qew `04747mn17`.
- [x] Recover all 30 written pointer and reference transmute warnings.
  Check the original and pinned UI cases in Qew `04746hwen`.
- [x] Recover the nine written inherent `use_self` signature sites.
  Verify explicit lifetime identity and the Rust 1.37 boundary.
  Qew `04745oz0m`.
- [x] Recover feature-gated day and week promotions in Qew `04744pe5w`.
  Verify inherited crate feature state with two targets sharing a module.
  [Issue #580](https://github.com/foundlings/whippy/issues/580).

Qew epic C prioritizes useful coverage of default-on and project-enabled checks.
Develop independent families in parallel. Share builds and run checks centrally.
Share typed evidence through the existing scanner. Rules overlap in the signals
they need and the groups they serve. Keep these links explicit and avoid assigning
a token, query or configuration to a single group.

- [x] Report distinct locations alongside strict [project comparisons](project-comparison.md) with `python3 scripts/compare-project.py`. Preserve differences in multiplicity, targets, modes and severity. [Qew 0470vi73v](https://github.com/foundlings/whippy/issues/244).
- [x] Recheck the [frozen project's remaining sites](project-comparison.md#rechecking-the-frozen-workspace) against the pinned driver. Track [Boolean predicates](https://github.com/foundlings/whippy/issues/243), [stable sorting](https://github.com/foundlings/whippy/issues/245), [success wrappers](https://github.com/foundlings/whippy/issues/246), [debug formatting](https://github.com/foundlings/whippy/issues/247) and [Unicode literals](https://github.com/foundlings/whippy/issues/248) independently.
- [x] Keep the [edit gate](../CONTRIBUTING.md#choose-the-check-you-need) free of builds and tests. Verify command selection and failure handling with `python3 -m unittest discover -s scripts -p test_gate.py`. [Qew 0470xrx82](https://github.com/foundlings/whippy/issues/249).
- [x] Track each delivery in the [breadth checklist](https://github.com/foundlings/whippy/issues/160) and keep its verified results separate from pending checks. [Qew 0470uhies](https://github.com/foundlings/whippy/issues/240) covers the initial cross-check.
- [x] Review [one PR per agent](https://github.com/foundlings/whippy/issues/241) for #220 through #239. Include per-rule controls, Qew and issue links, preserved change IDs and the observed verification results.
- [x] Compare 133 additional Clippy and 19 built-in checks in 20 parallel Qew issues. [Both selected profiles](measurements.md) retain all earlier sites.
- [x] Check the 29 built-in names and declared auxiliary sources with [the shared compiler controls](measurements.md#live-compiler-controls). [Qew 04715cpfj](https://github.com/foundlings/whippy/issues/250).
- [x] Restrict map key and unit argument queries in [#293](https://github.com/foundlings/whippy/issues/293) and [#294](https://github.com/foundlings/whippy/issues/294). The direct demand controls pass.
- [x] Restore the unchanged per-file requests in #293 and #782. Check the [disk census](measurements.md#incremental-evidence-checks) separately in #294 for 14 normal and 19 test answers. The former combined count omitted the normal graph.
- [x] Resolve bare pattern names, map components and direct retain assignments in issues #295 through #298. Keep the [measured comparisons](measurements.md#checking-the-expanded-rules) and the original quiet cases.
- [x] Check direct unit constructors, numeric casts and scoped aliases against the pinned driver in [#300](https://github.com/foundlings/whippy/issues/300), [#301](https://github.com/foundlings/whippy/issues/301) and [#302](https://github.com/foundlings/whippy/issues/302). Preserve edit reversals and the original module and policy checks.
- [x] Finish the 121-name review in #273 through #292. Run `python3 scripts/check-policy_settings.py` for the four independent policy reversals, malformed values and level overrides in #290. These controls cover selected cases for each name.
- [x] Verify renamed operands in direct recursive equality (#282) with `python3 scripts/check-recursive_calls.py`. Compare pointer equality and served reversals in both profiles.
- [x] Compare direct and grouped standard Hash imports with qualified Borrow implementations in #280. Run `python3 scripts/check-trait_contracts.py` for both profiles and served reversals.
- [x] Verify package and workspace conflict levels under Cargo settings and explicit deny and allow overrides in #291 with `python3 scripts/check-version_policy.py`.
- [x] Reconcile all 53 written `min_ident_chars` sites with the ordinary index and both selected profiles. Keep the independent trait implementation comparison and its five TOML sites in Qew `0473rtjch`. [Issue #532](https://github.com/foundlings/whippy/issues/532) and Qew `0473rgt1g`.
- [x] Land the remaining trait implementation parameter and verify all five TOML sites. [Issue #533](https://github.com/foundlings/whippy/issues/533) and Qew `0473rtjch`.
- [x] Recover the 25 primitive exponential and logarithm diagnostics and verify the crate-wide `no_std` exemption. [Issue #537](https://github.com/foundlings/whippy/issues/537) and Qew `0473tpy4k`.
- [x] Land all 32 specialized primitive `powf` diagnostics and verify both selected profiles. Qew `0473u9ka9`.
- [x] Recover the four remaining ordinary hypotenuse warnings in Qew `0473upqfa`.
- [x] Recover all 40 ordinary multiply-add warnings with const MSRV and hypotenuse precedence. Qew `0473v8ddn`.
- [x] Recover all 14 primitive squared-power warnings with preserved multiplicity. Qew `0473vwc81`.
- [x] Recover all 12 ordinary logarithm warnings in Qew `0473wb84s`.
- [x] Recover seven redundant casts after inherent floating-point `powi` calls and verify the complete replay in Qew `0473xrsd8`.
- [x] Recover six guarded borrowed unwrap diagnostics and preserve the complementary panic diagnostics in Qew `0473yhwdi`.
- [x] Recover ten direct guarded extraction diagnostics across both arms in Qew `0473z5nau`.
- [x] Recover 24 mismatched bit-width diagnostics involving standard `NonZero` integers and verify the Rust 1.97 threshold in Qew `0473zuo6c`.
- [x] Recover all 16 counter-free indexed-copy and clone diagnostics in Qew `047417y8s`.
- [x] Recover 11 indexed copy loops with trailing unit-step counters in Qew `04741r2df`.
- [x] Recover eight Boolean map and default extraction diagnostics in [issue #567](https://github.com/foundlings/whippy/issues/567) and Qew `04742a99b`.
- [x] Recover 22 Boolean map comparisons to Some or Ok in Qew `04742j7fe`.
- [x] Recover six written Boolean predicate chains in Qew `04742xx0m`.
- [x] Recover two declarative macro comparison operands in Qew `04743852z`.
- [x] Recover 26 synchronous infinite loops in Qew `04743g93t`.
- [x] Recover three async infinite loops in Qew `04743yv9e`.
- [ ] Recover three infinite loops with declarative macro bodies in Qew `047444b7f`.
- [ ] Account for rules outside the selected fixtures and preserve every retained match. Verify the selected, ordinary and original-driver evidence separately in [issue #325](https://github.com/foundlings/whippy/issues/325) and Qew `0471u1n2z`.
- [ ] Cover the two unobserved sites in `redundant_closure_call_early.rs` and check a malformed control. [Qew 04715cpnj](https://github.com/foundlings/whippy/issues/251).
- [ ] Land the iterator search diagnostics for [position predicates](https://github.com/foundlings/whippy/issues/327) and [find followed by is_none](https://github.com/foundlings/whippy/issues/328). Both selected profiles, the ordinary replay, original driver controls and served reversals passed locally. Keep string receivers and suggested edits as separate coverage gaps.
- [ ] Land Boolean Result variant query diagnostics for Qew `0472837ay`. The original driver controls, served reversal, both selected profiles and ordinary scan passed.
- [ ] Land [exact decimal integer-to-float cast diagnostics](https://github.com/foundlings/whippy/issues/353). Both selected profiles, the ordinary scan and original served controls passed for Qew `04726ut2q`.
- [ ] Land [generic ownership argument diagnostics](https://github.com/foundlings/whippy/issues/350). Both selected profiles, the ordinary scan and original served controls passed for Qew `04724bm9u`.
- [x] Retest inferred arguments and constructor re-exports with `python3 scripts/check-trait-coercion.py` and `python3 scripts/check-constructor-visibility.py`.
- [x] Verify 159 additional Clippy checks and their 20 families against original controls and 224 more UI inputs. Preserve both earlier profiles and check the [whole ordinary suite](clippy-scan.md).
- [x] Verify checked powers under unwrap and expect in both profiles with `python3 scripts/check-checked-powers.py`.
- [x] Test signed wrapping powers through a served edit in both profiles with `python3 scripts/check-wrapping-powers.py`.
- [x] Verify typed worker replies including literal extraction and appended return types with `python3 scripts/check-mode-cache.py`. Check dependency fan-out and eviction with `python3 scripts/check-query-reuse.py` and `python3 scripts/check-database.py`.
- [x] Verify overlapping integer patterns across match arms and the disjoint edit using `python3 scripts/check-arm-values.py`.
- [x] Verify test and constant exemptions independently for indexing, bounds and string slices with `python3 scripts/check-index-context.py`.
- [x] Check default-level differences on written attributes, scope and constant operations with `python3 scripts/check-decision-guards.py`. Retain prior sites on the [broad scan](clippy-scan.md).
- [x] Review all 501 registered checks against [upstream decisions](implementation-references.md). Keep compiler-only inputs visible in each rule’s scope.
- [x] Share one semantic decision between `suspicious_to_owned` and `implicit_clone`. Compare the driver and edited scans with `python3 scripts/check-cow-owned.py`.
- [x] Check both mask rules against generated input and the selected primary spans with `python3 scripts/check-masks.py` and `python3 scripts/compare-ui.py`.
- [x] Integrate 20 families with 131 additional Clippy names. Preserve prior primary locations and multiplicity in both selected profiles, compare levels on original controls and require edited and reversed reports to match clean scans.
- [x] Compare statement and item comments, Markdown fences, integer extrema and immediately indexed vectors with `python3 scripts/check-rule-boundaries.py` and the [full replay](clippy-scan.md).
- [ ] Land standard ownership copies before `split` after joint verification. The driver, served reversal and both [replays](clippy-scan.md) preserve prior matches. The custom `ToString` site remains a known difference. [Qew 04720eobg](https://github.com/foundlings/whippy/issues/346).
- [ ] Verify the 114 stable written endian conversion sites in [issue #362](https://github.com/foundlings/whippy/issues/362) and Qew `04729fw0w`. Track nightly float and macro-origin cases separately.
- [ ] Land eager-safe lazy fallback paths and fields with regenerated replay baselines. See Qew `047245c92`.
- [ ] Land the additional Option and Result fallback methods with their priority controls and replay baselines. See Qew `0472590f3`.
- [ ] Use the pinned implementations to expand default checks, starting with incorrect diagnostics and misses in the [project comparisons](project-comparison.md). Track per-rule limits separately from implementation counts.
- [ ] Measure enabled checks and unique findings in large projects. Retire a Clippy job only where its required behavior and cost have been compared. Track unproven cases openly.

- [ ] Land the [breadth checkpoint](https://github.com/foundlings/whippy/pull/345)
  and [combined coverage draft](https://github.com/foundlings/whippy/pull/369)
  after full fresh-clone verification. Preserve the cited jj change IDs.
- [ ] Integrate the reviewed [endian](https://github.com/foundlings/whippy/pull/372),
  [map iterator](https://github.com/foundlings/whippy/pull/374),
  [immediate collection](https://github.com/foundlings/whippy/pull/375), and
  [manual pop](https://github.com/foundlings/whippy/pull/376) deliveries.
  Replay their union against the ordinary corpus and both selected profiles.
  Verify zero lost sites, extras, severity differences or failed inputs.

## Fast feedback for Rust projects

- [x] Resolve single and multiple missing variants together with `python3 scripts/check-wildcards.py`. Compare aliases, library enums and partial patterns using independent levels.

- [x] Compare existing Cargo diagnostics with [saved Whippy reports](project-comparison.md). Check multiplicity, primary starts, levels, missing fixes and failed inputs. Use `python3 scripts/check-replay.py` to verify the two source replays against independent driver copies.

- [x] Check reached feature values, bare flags, declaration extensions and scoped levels with `python3 scripts/check-cfg-features.py`. Keep unsupported declarations and build-script inputs visible.

Track [epic A](https://github.com/foundlings/whippy/issues/25) with `qew plan status A`. Prioritize the time from an edit to useful, trustworthy diagnostics. Never compile the inspected project or execute its build scripts or procedural macros.

Use Clippy as the per-rule diagnostic reference. Use only published nagz documentation and original black-box controls for its behavior and speed. Use rust-analyzer libraries in the worker to answer selected semantic questions. The [nagz release inventory](nagz-inventory.md) and [Clippy driver inventory](clippy-catalog.md) reveal gaps. Track full compatibility separately with `qew plan status B`. Epic A measures speed and diagnostic quality.

- [x] Check literal while loops and redundant statement semicolons against both drivers and served edits with `python3 scripts/check-statements.py`.
- [x] Check integer match-arm overlap sites, levels and constant edits with `python3 scripts/check-overlap.py` and both UI profiles.
- [x] Verify human coverage counts including empty categories and setup failures with `cargo test -p whippy report::tests`.
- [x] Check private functions in self-contained roots with `python3 scripts/check-dead-functions.py`. Require every built-in occurrence in the [live control](measurements.md#live-compiler-controls).
- [x] Check reachable conditional names, inherited declarations and build-script gaps with `python3 scripts/check-cfg-names.py`.
- [x] Check simple unused function parameters, identity expectations and served edits against the [live controls](measurements.md#live-compiler-controls) with `python3 scripts/check-parameters.py`.
- [x] Check ordered lint flags, levels and cache reuse with `python3 scripts/check-levels.py`. Verify that `-Dwarnings` preserves the Clippy profile site multiset while changing warning levels to errors.
- [x] Count registered rules and example occurrences separately. Check the [compiler inventory](rustc-catalog.md) and [live controls](measurements.md#live-compiler-controls) against both pinned drivers.
- [x] [Measure served edits](measurements.md#served-edits) against cache-free references with `python3 scripts/benchmark-edits.py --consumers 2 --samples 3`.
- [x] Verify independent branch reuse, transitive dependencies, request reordering and cache damage with `python3 scripts/check-query-reuse.py` and `python3 scripts/check-mode-cache.py`.
- [x] Verify one supervised worker per served stream, isolated request frames and failure recovery with `python3 scripts/check-worker-session.py`.
- [x] Compare database identities, edits, disk reuse and retention limits in `python3 scripts/check-database.py`. Review [latency, CPU and RSS](measurements.md#reusing-the-semantic-worker-and-database) across all three builds.
- [ ] Follow the [incremental analysis plan](incremental.md) in Qew 0470dj4c6. Measure definition-level recomputation separately from executed Whippy questions. Treat test and proof impact separately.
- [x] Verify mixed generic and elided reference inputs in both callback orders with `python3 scripts/check-profile-forwarding.py`.
- [x] Check Clippy forwarding warnings for concrete Deref wrappers and LazyCell callbacks with `python3 scripts/check-profile-forwarding.py`. Keep behavior-changing edits out of the output.
- [x] Compare numeric closure result heuristics and cached profiles with `python3 scripts/check-numeric-fallback.py`.
- [x] Verify Clippy cast reduction and sign heuristics with `python3 scripts/check-profile-casts.py`. Check cache isolation on profile switches.
- [x] Separate human warning severity from the native failure status with `python3 scripts/check-profiles.py`.
- [x] Verify explicit Clippy and nagz exit and argument-location profiles with `python3 scripts/check-profiles.py`.
- [x] Compare fourteen shared names with [original nagz controls](nagz-comparison.md) using `python3 scripts/compare-nagz.py PATH_TO_NAGZ --check`.
- [x] Account for every file in the [pinned Clippy suite](clippy-suite.md) with `python3 scripts/clippy_suite.py --check`. Verify the complete download with `--verify`.
- [x] Reconcile matches, wrong levels, missed locations, failed inputs and extras on the [ordinary indexed UI set](clippy-scan.md) with `python3 scripts/scan_ui.py --verify`.
- [x] Compare shared start and end diagnostics for written if chains, preserve identical-block precedence, and verify served reversal with `python3 scripts/check-shared-if-branches.py`. Qew `0474fewa5` tracks the corpus delta.
- [x] Compare concrete callable coercions with inferred closure controls in `python3 scripts/check-auto-deref-callables.py`. Qew `0474g6qfm` tracks the fixture delta.
- [x] Compare concrete constructor field coercions with inferred tuple and record controls using `python3 scripts/check-auto-deref-constructors.py`. Qew `0474gjp2p` tracks the fixture delta.
- [x] Compare written closure return coercions and inferred return controls using `python3 scripts/check-auto-deref-closure-returns.py`. Qew `0474gusd3` tracks the fixture delta.
- [x] Compare nested borrows, generic Deref returns and typed match arms using `python3 scripts/check-auto-deref-contexts.py`. Qew `0474h3x64` tracks the final four pinned fixture sites.
- [x] Classify every pinned stderr file and validate [reference locations](clippy-references.md) against the selected controls with `python3 scripts/clippy_index.py --verify`.
- [x] Pin both release inventories and record unknown behavior separately under #26.
- [ ] Verify every applicable Clippy UI case and compare nagz with original positive and negative controls. Check macros and type-dependent behavior without running project code.
- [ ] Compare each tool on independent projects, including workspace and changed-file scans. Check multiplicity, location, severity and fixes. Document conflicting behavior and verify compatible modes before claiming parity.

- [x] [Measure first, warm and edited scans on Whippy and a portable workspace](measurements.md#full-scans-and-a-provider-edit). Report elapsed and CPU time, peak memory, disk usage, per-rule counts and gaps. Verify unchanged results on identical inputs and compare edited results to fresh analysis.
- [x] [Separate worker source costs](measurements.md#worker-source-lookup). Module lookup dominates the measured Source interval.
- [x] [Reuse the worker database across modes](measurements.md#one-source-snapshot-across-modes) while retaining separate cfg graphs and validating file digests.
- [x] Bound semantic answer serialization and reject oversized files with `cargo test --locked --release -p whippy-worker reuse::tests`.
- [x] [Fingerprint each loaded snapshot once](measurements.md#one-fingerprint-per-request) and enter a new graph only on a cache miss.
- [ ] Use the measurements to select the biggest avoidable cost. Separate discovery, source traversal, worker loading and inference. Keep disk reuse bounded and reject stale evidence.
- [x] Check every pinned arithmetic location and multiplicity with `python3 scripts/compare-ui.py`. Keep configured arithmetic exemptions and macro expansion open under Qew 046y82veb.
- [x] Compare direct core identity conversions and fixed-width integer widening against Clippy. See [measurements](measurements.md) for controls and remaining gaps.
- [x] Verify iterator identity, direct sequence access and float truncation at [pinned and live sites](measurements.md), including same-file macro templates.
- [x] Compare direct integer narrowing, integer division and local custom indexing against the pinned and live [controls](measurements.md).
- [x] Separate typed questions from emission without changing the dependency graph. Check scope and target selection with `python3 scripts/check-policy.py`.
- [x] Check conventional external module paths and independently inferred numbers with the [live controls](measurements.md#inference-and-scan-scope). Broader inference remains open.
- [x] Check direct reference lifetimes and argument borrows with `python3 scripts/check-lifetimes.py` and `python3 scripts/check-needless-borrow.py`.
- [x] Protect [retained locations and independent replay](measurements.md#retained-locations-and-independent-replay), including grouped divisions and written assertion arguments.
- [x] Compare primitive cast risks and constant array bounds, verify lint severity in JSON and [measure scan costs](measurements.md#cast-and-array-bounds-cost).
- [x] Bring every lint in the current pinned sample into the scored comparison. Check fieldless enum truncation, repeated operands and both module layouts with the [live comparisons](measurements.md).
- [ ] Choose the next rules by usefulness, false-positive risk and measured cost. Keep paired controls and exact per-site comparisons. Preserve the existing gate and document unsupported cases.

The epic groups review decisions. Individual fixtures may cover multiple lints and each lint may use several evidence sources. Retain those links through per-lint observations and jj evidence. Only require another task when an agreed check depends on it.

## Standalone foundation

- [x] Verify standalone fixtures and the issue mirror. Keep private history local.
- [x] Follow local path dependents and newly configured restrictions in changed mode. Files, units, dependencies and policies retain their many-to-many links through explicit visits. A directory tree alone loses cross-package use.
- [x] Compare wildcard enum arms, direct missing fields and pending async expectations against live controls.
- [x] Enforce a floor and reject extra primary locations across the scored UI suite.
- [x] Bound persistent metadata and semantic batches. Preserve per-mode evidence and evaluate lint policy on each scan.
- [x] Compare qualified clones and value receivers against Clippy with `python3 scripts/check-qualified-clone.py`.
- [x] Check signed arithmetic and powers before unsigned casts with `python3 scripts/check-sign-arithmetic.py`.
- [x] Check direct forwarding to safe functions and tuple constructors with `python3 scripts/check-forwarding.py`.
- [x] Compare same-file `macro_rules!` record fields, call-site levels and arm edits with `python3 scripts/check-template-fields.py`.
- [x] Check redundant record field names and the Rust 1.17 boundary with `python3 scripts/check-field-names.py`.
- [x] Check nested condition grouping and comment placement with `python3 scripts/check-conditions.py`.
- [x] Check receiver adjustments in method forwarding with `python3 scripts/check-method-forwarding.py`.
- [x] Check identity conversions in standard mapping methods with `python3 scripts/check-map-identity.py`.
- [x] Reuse the unaffected mode for isolated question changes. Replay both orders, local path and unwrap changes, repeated and new shared macro targets with `python3 scripts/check-mode-cache.py`.
- [x] Resolve configured primitive and slice methods, including function items, and show the configured reason. Run `python3 scripts/check-primitive-methods.py`.
- [x] Check conversions into sole IntoIterator bounds with `python3 scripts/check-iterator-arguments.py`.
- [x] Check receiver borrows with `python3 scripts/check-borrow-receivers.py`.
- [x] Check nested output lifetimes and callable bounds with `python3 scripts/check-nested-lifetimes.py`.
- [x] Resolve the external disallowed method and type fixtures with a separate locked graph. Run `python3 scripts/ui_workspace.py fetch` then `python3 scripts/compare-ui.py`.
- [x] Verify auxiliary dependencies and open enum catch-alls with `python3 scripts/check-lint.py wildcard_enum_match_arm` and `PYTHONPATH=scripts python3 -m unittest test_ui_workspace`.
- [x] Check independent shared closure inputs and coercions with `python3 scripts/check-forwarding.py`.
- [x] Verify immediately invoked forwarding closures with `python3 scripts/check-forwarding.py`.
- [x] Compare evaluation counts for borrowed function and custom Deref wrappers with `python3 scripts/check-forwarding.py`.
- [x] Check static Option fallback closures and compile replacement controls with `python3 scripts/check-forwarding.py`.
- [x] Verify empty vector closures and expectations with `python3 scripts/check-forwarding.py`.
- [x] Resolve written derive lists without procedural execution with `python3 scripts/check-derives.py`.
- [x] Verify lifetime elision on simple borrowed trait objects with `python3 scripts/check-nested-lifetimes.py`.
- [x] Check panic macro and panic_any exemptions in a test-only harness with `python3 scripts/check-panic-context.py`.
- [x] Verify numeric fallback in unused standard vec lists with `python3 scripts/check-numeric-fallback.py`.
- [x] Check signed extraction chains including unchecked Option and Result payloads with `python3 scripts/check-sign-loss.py`.
- [x] Verify borrowed binary callbacks in Iterator::reduce with `python3 scripts/check-forwarding.py`.
- [x] Compare wildcard error callbacks in direct and printed calls with `python3 scripts/check-error-mapping.py`.
- [x] Check complete struct updates against resolved fields with `python3 scripts/check-record-updates.py`.
- [x] Resolve concrete arguments in inline bounds and verify standard trait exemptions with `python3 scripts/check-generic-by-value.py`.
- [x] Check named generic parameters and shared reference blanket implementations with `python3 scripts/check-generic-by-value.py`.
- [x] Check mutable union projections and verify inner borrow removals with `python3 scripts/check-borrow-receivers.py`.
- [x] Count concrete tuple payloads in generic enums and check balanced variants with `python3 scripts/check-variant-tuples.py`.
- [x] Verify borrowed zero-argument callbacks at synchronous free functions with `python3 scripts/check-forwarding.py`.
- [x] Verify borrowed generic callbacks against resolved callable obligations with `python3 scripts/check-forwarding.py`.
- [x] Verify widening in runtime macro templates and suppress generated constants with `python3 scripts/check-template-casts.py`.
- [x] Verify independent sign and truncation levels on expanded casts with `python3 scripts/check-template-casts.py`.
- [x] Check integer literals and primitive limits in local macro casts with `python3 scripts/check-template-casts.py`.
- [x] Verify discarded single-field generic constructors with `python3 scripts/check-numeric-fallback.py`.
- [x] Check independent numeric method arguments with `python3 scripts/check-numeric-fallback.py`.
- [x] Check numeric fallback in unused closure results with `python3 scripts/check-numeric-fallback.py`.
- [x] Check independent input lifetimes on returned callable traits with `python3 scripts/check-nested-lifetimes.py`.
- [x] Restore the pinned external macro library and check all written disallowed calls with `python3 scripts/compare-ui.py`.
- [x] Check iterator substitutions with one additional trait obligation and test removal on isolated controls in `scripts/check-iterator-arguments.py`.
- [x] Verify adjusted IntoIterator arguments against `scripts/check-iterator-arguments.py`.
- [x] Distinguish standard debug borrows from consuming macro uses with `scripts/check-debug-borrows.py`.
- [x] Verify reference depths in declared tuple parameters with `scripts/check-needless-borrow.py`.
- [x] Check shared tuple fields in typed bindings and Option defaults with `scripts/check-needless-borrow.py`.
- [x] Check shared borrows in inferred match arms, block tails and loop exits with `scripts/check-needless-borrow.py`.
- [x] Verify reborrows in typed locals and match arguments with `scripts/check-needless-borrow.py`.
- [x] Check signed and unsigned min and clamp limits with `scripts/check-integer-casts.py`.
- [x] Check unsigned parameter bounds, both mask orders and exact literal reductions before narrowing with `python3 scripts/check-integer-casts.py`.
- [x] Check typed receiver elision at the Rust 1.81 boundary in `scripts/check-nested-lifetimes.py`.
- [x] Check repeated callback borrows and loop reuse in `python3 scripts/check-forwarding.py`.
- [x] Verify stateless local callable forwarding with `python3 scripts/check-forwarding.py`.
- [x] Check numeric fallback in literal match inputs, patterns and results with `python3 scripts/check-numeric-fallback.py`.
- [x] Exercise an independent typed evidence consumer with `python3 scripts/check-methods.py`.
- [x] Resolve configured standard macro exports and verify canonical paths with `python3 scripts/check-macro-reexports.py`.
- [x] Check calls before and after block-local macro declarations and pin statement and function lint levels in the same script. See `docs/measurements.md` for the intentional differences.

## Remaining limits

Use `qew ready` for the open issues. Improve aliases, generated items and target selection with paired positive and negative controls. Keep duplicate-site comparisons exact. Further performance work should separate cold inference from reuse and include invalidation costs.
