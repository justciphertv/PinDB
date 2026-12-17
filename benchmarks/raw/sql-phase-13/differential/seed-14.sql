CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 5, 'lcs'), (2, 5, -9, 'zkm')
SELECT * FROM t3
UPDATE t3 SET s = s || 'zudpy' WHERE k * 2 >= 17
SELECT k % 2, k + 6 FROM t3 WHERE s = s
INSERT INTO t1 (id, v, name) VALUES (12, 10, 'i')
UPDATE t3 SET s = 'ew' WHERE NOT (('v' || s <> 'oigu') OR (17 = -20))
UPDATE t1 SET name = 'tmgxp' WHERE (-3 = 49) AND ((name || 'vk' <= 'jv') OR (name <= 'mwe'))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE s || 'wq' <= 'maedw'
UPDATE t2 SET c = 'rgtw' WHERE NOT (NOT (c = c))
SELECT k % 7, k + 9, k FROM t3
UPDATE t1 SET name = 'wi', v = v + 7 WHERE name IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -16, 'oxyr'), (5, 5, -11, 'azfr')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET v = v + 3 WHERE NOT (id <> -49)
COMMIT
INSERT INTO t3 (k) VALUES (27), (12), (11)
BEGIN
DELETE FROM t3 WHERE (s <= s) AND ((s < s) OR (s <> s))
SELECT id + 7, v / 3, id FROM t1 WHERE NOT (name IS NOT NULL)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (24, 'pvsc'), (30, 'gwdy'), (24, 't')
UPDATE t1 SET v = v % 2 WHERE id <= id
INSERT INTO t3 (k, s) VALUES (5, 'o'), (1, 'v'), (5, 'nzcj')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -27, 'w'), (2, 1, 16, 'cnr')
UPDATE t1 SET v = v - 8, name = 'ker'
INSERT INTO t1 (id, v, name) VALUES (-4, 19, 'y'), (23, NULL, 'rlbj'), (35, 25, 'a')
DELETE FROM t3
SELECT 30, k FROM t3 WHERE NOT (k + 7 <= 8)
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k) VALUES (4)
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -32, 'fgw')
INSERT INTO t1 (id, v, name) VALUES (29, -39, 'hdzor')
SELECT k FROM t3
INSERT INTO t3 (k, s) VALUES (8, 'g')
DELETE FROM t2 WHERE a <= n
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t1 WHERE (NOT (name IS NULL)) AND (id > id)
COMMIT
UPDATE t1 SET v = v + 9, name = 'o' WHERE (NOT (id = 50)) AND ((name IS NULL) AND (id IS NOT NULL))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k FROM t3 WHERE s >= 'w'
DELETE FROM t1
UPDATE t2 SET c = 'dose' WHERE (a < -40) OR (NOT (a <> -47))
DELETE FROM t2
UPDATE t2 SET n = n - 5 WHERE NOT (NOT (c >= 'm'))
SELECT * FROM t2
DELETE FROM t2 WHERE NOT (a - 9 <= 8)
SELECT k, k, k + 9 AS al2 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT a - 6, n AS al1, a - 2 FROM t2 WHERE n <= b
DELETE FROM t2 WHERE c = c
DELETE FROM t1
SELECT b, a AS al1, n FROM t2
UPDATE t1 SET name = name || 't' WHERE name < name
SELECT * FROM t3 WHERE k <> 29
DELETE FROM t3 WHERE (NOT ('afk' || s = 'quma')) AND (NOT (s < s))
DELETE FROM t2 WHERE (NOT (b * 2 < 5)) OR (42 < -39)
INSERT INTO t3 (k, s) VALUES (9, 'd'), (11, 'aefc'), (8, 'iiq')
DELETE FROM t1 WHERE NOT (NOT (id > v))
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (26, -2, NULL)
UPDATE t3 SET s = 'hjf'
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, NULL, 't'), (1, 6, 16, 'flz')
INSERT INTO t1 (id, v, name) VALUES (23, -49, 'l'), (33, 37, NULL)
INSERT INTO t3 (k, s) VALUES (29, 'saie')
SELECT * FROM t3 WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (35, -43, 'mw')
SELECT k / 7, s FROM t3
DELETE FROM t3 WHERE k < k
SELECT * FROM t1 WHERE id > id
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'q'), (3, -34, 'ex'), (22, 2, 'zr')
INSERT INTO t1 (id, v, name) VALUES (6, NULL, 'jry')
SELECT * FROM t1 WHERE (name < name) OR (name = name)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 21, 'pogff')
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 't')
SELECT 26, name FROM t1 WHERE ((name IS NOT NULL) AND (name || 'n' > 't')) AND ((id > -1) OR (v <= id))
INSERT INTO t1 (id, v, name) VALUES (38, -25, 'kgvwk')
SELECT id, id FROM t1
SELECT * FROM t2
DROP TABLE t1
UPDATE t3 SET s = s || 'd' WHERE (k = 23) OR ('hy' || s = 'pqice')
INSERT INTO t3 (k, s) VALUES (2, 'tyiyt')
ROLLBACK
BEGIN
DELETE FROM t3 WHERE k <> -32
INSERT INTO t3 (k, s) VALUES (23, 'uaaue')
DELETE FROM t1
SELECT c, b - 5 FROM t2 WHERE a <= -32
SELECT name, 32 FROM t1 WHERE NOT ((name IS NULL) OR (name >= name))
SELECT n + 8 AS al0 FROM t2 WHERE (c = c) OR (n - 6 <= -35)
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 13, 'fayoo'), (6, 0, 42, 'nzzge')
INSERT INTO t1 (id, v, name) VALUES (33, 40, 'nlu'), (7, 6, NULL), (24, -11, 'dww')
DELETE FROM t1 WHERE (name IS NOT NULL) AND (id >= id)
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT n + 3 AS al0 FROM t2 WHERE n < n
UPDATE t2 SET n = n % 2, c = 'lhnnw' WHERE (NOT (n IS NOT NULL)) OR (c <= c)
SELECT k - 4 AS al0, k % 3 AS al1 FROM t3 WHERE k IS NOT NULL
UPDATE t2 SET c = 'auyym', n = n + 8 WHERE b = n
INSERT INTO t1 (id, v, name) VALUES (8, -43, 'nh'), (19, NULL, 'bviis'), (23, NULL, 'kqj')
SELECT k - 5, k AS al1, k FROM t3 WHERE ((s <> s) AND (k < k)) OR (s <= 'gy')
UPDATE t2 SET c = c || 'p'
SELECT * FROM t2 WHERE ((b > n) AND ('ksb' || c <> 'bqt')) AND (b < b)
SELECT v, -40 AS al1, id FROM t1
UPDATE t1 SET v = -40, name = 'glhs' WHERE NOT ((id IS NULL) AND (id = v))
COMMIT
BEGIN
UPDATE t1 SET name = 'nlek', v = v % -3 WHERE (v IS NULL) AND (NOT (name IS NOT NULL))
SELECT 24 AS al0, k, k FROM t3
INSERT INTO t1 (id, v, name) VALUES (35, -32, NULL), (0, -20, NULL), (21, 50, 'rvhe')
DELETE FROM t1
SELECT * FROM t3 WHERE k > k
INSERT INTO t1 (id, v, name) VALUES (11, -14, 'polvb'), (12, -9, 'ezdu'), (23, 0, 'rtmhy')
DELETE FROM t3 WHERE ((s IS NULL) OR (k < 16)) AND ((k = k) AND ('mnpvr' < 'tew'))
INSERT INTO t1 (id, v, name) VALUES (1, 39, 'kps'), (-5, -49, 'bvcm')
INSERT INTO t3 (k) VALUES (18)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -8, NULL)
INSERT INTO t1 (id, v, name) VALUES (5, -9, 'jluoe')
UPDATE t1 SET v = v - 7, name = name || 'mu' WHERE v <> id
COMMIT
BEGIN
UPDATE t3 SET s = 'vsozw' WHERE k >= 17
INSERT INTO t3 (k, s) VALUES (15, 'dr')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k) VALUES (18)
INSERT INTO t1 (id, v, name) VALUES (39, 12, 'ud'), (40, -10, 'b'), (39, 3, 'n')
SELECT c FROM t2 WHERE (b < -44) OR (b + 4 > 32)
SELECT * FROM t3 WHERE k = -13
SELECT v FROM t1
INSERT INTO t3 (k, s) VALUES (25, 'smix'), (19, 'eoh')
COMMIT
BEGIN
SELECT b - 5, n, b AS al2 FROM t2 WHERE (b <= -4) OR (c || 'znpo' > 'ppp')
INSERT INTO t1 (id, v, name) VALUES (25, 13, 'm'), (7, NULL, 'hzewg'), (4, -13, 'ab')
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -15, 'czmzu'), (3, 5, 37, 'mwkx')
DELETE FROM t1 WHERE id IS NULL
UPDATE t1 SET v = 8 WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (15, -3, 'feo'), (-2, 47, 'thpz'), (19, 48, 'elv')
UPDATE t1 SET name = 'myka' WHERE name = name
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t1 WHERE (NOT (id * 3 > 31)) AND ((v <= 47) OR (43 < -6))
SELECT k + 6 AS al0, k / 7, k - 7 AS al2 FROM t3 WHERE k < k
COMMIT
BEGIN
DELETE FROM t1 WHERE v > id
SELECT c FROM t2
SELECT id - 4 AS al0 FROM t1 WHERE (id >= 45) AND (NOT ('ttjnl' >= 'hkvu'))
UPDATE t1 SET name = name || 'eg', v = v - 8
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = c || 'czcsw', n = 30 WHERE n < 26
UPDATE t2 SET c = c || 'bjhze' WHERE (n IS NULL) OR ((a IS NOT NULL) OR (n % 7 <= 28))
COMMIT
BEGIN
UPDATE t1 SET name = name || 'pifl', v = v % 7
SELECT a / -3, -12, c FROM t2 WHERE ((n IS NULL) OR (b IS NOT NULL)) OR ((n + 9 >= 21) OR (a - 2 <> -49))
DELETE FROM t1 WHERE ((v + 8 < -17) OR ('dxmax' = 'eo')) OR (NOT (id < 20))
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'crsk' WHERE k * 2 >= -39
UPDATE t2 SET n = n % 2
COMMIT
BEGIN
SELECT * FROM t1 WHERE (NOT (id <= id)) AND (name IS NULL)
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -16, 'qykjr'), (2, 6, -27, 'kmjz'), (1, 6, 23, 'm')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 26, NULL), (5, 4, 45, 'og'), (0, 5, -50, 'l')
INSERT INTO t1 (id, v, name) VALUES (39, -16, 'ww'), (17, -46, 'e')
UPDATE t2 SET c = c || 'ov' WHERE NOT (c <> c)
UPDATE t2 SET n = 24 WHERE n = 47
INSERT INTO t3 (k, s) VALUES (22, 'kpc'), (18, 'wy')
UPDATE t3 SET s = s || 'i' WHERE s || 'zit' <> 'diy'
UPDATE t1 SET v = 37, name = name || 'zomgf' WHERE name IS NOT NULL
SELECT * FROM t1 WHERE 'rwgjd' || name < 'wengv'
SELECT b FROM t2 WHERE c IS NOT NULL
SELECT s, k - 2, k FROM t3 WHERE s <= s
COMMIT
DELETE FROM t1 WHERE v > v
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = n + 4 WHERE n >= b
UPDATE t1 SET v = 22
UPDATE t3 SET s = s || 'nevu'
UPDATE t3 SET s = s || 'a' WHERE NOT (k <> k)
SELECT * FROM t1 WHERE 'sers' || name >= 'hx'
INSERT INTO t1 (id, v, name) VALUES (16, -47, 'ywxgl')
COMMIT
UPDATE t3 SET s = s || 'z'
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, NULL, 'h'), (2, 0, 34, 'o'), (4, 1, -7, 'og')
SELECT v, v / 3 AS al1 FROM t1 WHERE ((v IS NOT NULL) OR (id IS NOT NULL)) AND (v <> -13)
INSERT INTO t3 (k) VALUES (30), (4)
SELECT name, v AS al1, 47 AS al2 FROM t1 WHERE NOT (NOT ('mvkb' <> 'b'))
INSERT INTO t3 (k) VALUES (28)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -41, 'xtb'), (6, 5, 39, 'u'), (6, 4, -4, 'yrs')
SELECT b + 3 AS al0, n + 7 AS al1, n + 8 FROM t2 WHERE NOT (a <> -33)
INSERT INTO t3 (k, s) VALUES (11, 'rqq')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (36, NULL, 'igor')
INSERT INTO t1 (id, v, name) VALUES (15, -30, NULL), (29, 35, 'irwe'), (17, -30, 'zm')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = n - 4, c = c || 'ju' WHERE a <> 35
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 36, 'lgii'), (2, 4, -3, NULL)
INSERT INTO t3 (k, s) VALUES (10, 'qmb')
SELECT id FROM t1 WHERE id > v
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (7, NULL, NULL), (10, 47, NULL), (2, 40, 'lejdf')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (3, 'e'), (3, 'o'), (17, 'crlsv')
UPDATE t3 SET s = s || 'tt' WHERE (NOT (k * 3 < 45)) AND ((k % -3 > -20) OR (k - 5 < -16))
SELECT v + 5 AS al0, id % 7 AS al1 FROM t1 WHERE v + 5 > -37
DELETE FROM t2 WHERE c = 'dz'
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 43, 't')
UPDATE t2 SET n = n % -3 WHERE n + 5 <= 8
SELECT s, s, s FROM t3
SELECT s FROM t3 WHERE s IS NULL
UPDATE t2 SET c = c || 'bhzqu', n = n % 7 WHERE a = 30
UPDATE t3 SET s = 'an'
UPDATE t2 SET n = n + 4
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -12, NULL)
UPDATE t2 SET c = 'w', n = n + 4
SELECT * FROM t3
UPDATE t1 SET v = v + 7 WHERE NOT ((v > id) OR ('aw' = 'k'))
SELECT k + 9 AS al0 FROM t3 WHERE ((k * 3 = -26) AND (k >= k)) OR ((s || 'ffi' <> 'nn') AND (k > k))
INSERT INTO t1 (id, v, name) VALUES (28, 28, 'fmstv'), (-1, -31, 'g')
UPDATE t1 SET v = v - 5, name = 'vjczb' WHERE (NOT (v >= 35)) AND (v IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (-5, -50, 'zsk'), (-4, NULL, 'gmb'), (27, 39, 'f')
SELECT * FROM t2 WHERE (b <= a) OR (a - 4 <= -41)
INSERT INTO t1 (id, v, name) VALUES (12, 43, NULL), (3, 14, 'gtku')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, a FROM t2
UPDATE t1 SET name = 'oih'
INSERT INTO t1 (id, v, name) VALUES (-5, -26, 'jzmy')
DROP TABLE IF EXISTS t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT b / 3 AS al0 FROM t2 WHERE c >= c
INSERT INTO t3 (k, s) VALUES (25, 'tklrx')
SELECT k, s FROM t3 WHERE k >= 28
SELECT id % 2, id, id / 7 AS al2 FROM t1 WHERE NOT ((name IS NULL) OR (name >= 'dhmuu'))
SELECT c, c, b FROM t2 WHERE c IS NULL
SELECT id - 3, v, name FROM t1 WHERE id >= id
SELECT name, v FROM t1 WHERE NOT ((id IS NOT NULL) OR (id IS NULL))
COMMIT
BEGIN
SELECT * FROM t3 WHERE NOT ((k - 9 <> -31) OR (k < k))
SELECT a - 9 AS al0, -30 AS al1 FROM t2 WHERE ((n IS NOT NULL) OR (c || 'ugm' < 't')) OR (b = 24)
SELECT * FROM t3 WHERE NOT ((k = k) OR (k + 9 = 37))
DELETE FROM t1
SELECT k / 3, k, k FROM t3 WHERE ((k >= -42) OR (k + 4 > -6)) AND (NOT (s IS NOT NULL))
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (22, 'jsy')
SELECT * FROM t3
SELECT v FROM t1 WHERE v + 5 >= 22
UPDATE t3 SET s = s || 'okrkb' WHERE 'zn' || s < 'tuiq'
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -46, 'e'), (2, 0, -25, 'fvg'), (3, 5, -50, NULL)
DELETE FROM t3 WHERE NOT (NOT (k * 2 >= -10))
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT c, a FROM t2
INSERT INTO t1 (id, v, name) VALUES (-4, -28, 'mjsfw'), (11, -4, 'v')
SELECT * FROM t1 WHERE NOT ('kpzp' <= 'jaeie')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -26, 'xrkl')
INSERT INTO t3 (k) VALUES (14)
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -10, 'sju')
INSERT INTO t3 (k, s) VALUES (8, 'drjdq'), (12, NULL)
SELECT a + 6, a AS al1 FROM t2
DELETE FROM t2 WHERE c = c
SELECT k, k % 2, k FROM t3 WHERE k IS NULL
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b % 2 AS al0, b / 7 FROM t2 WHERE b IS NULL
DELETE FROM t1 WHERE name || 'fodkd' < 'pjc'
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (1, 'gguek'), (2, 'wnrcl'), (9, 'babz')
ROLLBACK
BEGIN
DELETE FROM t2 WHERE n IS NULL
UPDATE t1 SET v = v + 9 WHERE (('m' || name <= 'oqfiq') OR (id + 5 <> -30)) AND (v IS NOT NULL)
UPDATE t1 SET name = 'q', v = -13 WHERE (id = v) AND ((v + 4 > -38) OR (name = name))
UPDATE t1 SET v = v % 7 WHERE (v = id) OR (NOT (id < -31))
SELECT * FROM t1 WHERE 'mw' = 'r'
SELECT * FROM t2 WHERE NOT (a <> a)
COMMIT
BEGIN
UPDATE t3 SET s = s || 'viv' WHERE 'trjlx' || s < 'ltyh'
COMMIT
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'p')
SELECT c, b / 2 AS al1, n AS al2 FROM t2 WHERE (c < c) OR (NOT (c IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (0, 49, 'dqqh'), (-1, NULL, 'anv'), (-1, 7, 'ukthb')
INSERT INTO t3 (k, s) VALUES (13, 'z'), (30, 'wmeue'), (30, 'ackqj')
SELECT n FROM t2 WHERE c < c
INSERT INTO t1 (id, v, name) VALUES (6, -18, 'snz'), (13, -10, 'de'), (5, -21, 'v')
SELECT * FROM t3 WHERE k <> -29
UPDATE t2 SET n = n - 7
UPDATE t3 SET s = s || 'yi' WHERE s >= s
UPDATE t2 SET n = n % 2, c = 'e'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n - 1 WHERE n <> a
UPDATE t1 SET v = v + 1 WHERE (v IS NULL) OR (('wup' <= 'lqb') AND (v <= -37))
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, NULL, 'fh'), (0, 4, 50, NULL), (5, 5, -46, 'issf')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 36, 'xa'), (3, 1, 5, 'j'), (3, 2, 20, 'lymt')
COMMIT
BEGIN
DELETE FROM t1 WHERE (NOT (v IS NULL)) OR ((v >= -50) OR (v <> id))
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 36, NULL)
SELECT s, k FROM t3 WHERE (k IS NOT NULL) OR (s IS NOT NULL)
SELECT k % -3 FROM t3 WHERE (k > 29) AND ((k IS NOT NULL) OR (k >= 34))
SELECT id / -3 FROM t1 WHERE name >= name
COMMIT
BEGIN
UPDATE t3 SET s = 'p'
SELECT a, a AS al1 FROM t2 WHERE (c || 'ijbtc' <> 'u') AND ((a + 9 = 1) OR (n * 3 < 3))
UPDATE t1 SET v = v + 1
INSERT INTO t1 (id, v, name) VALUES (38, 22, 'kfv'), (3, NULL, NULL)
SELECT id FROM t1 WHERE (v IS NOT NULL) OR (id >= id)
UPDATE t2 SET c = c || 'azol' WHERE b = n
INSERT INTO t3 (k, s) VALUES (0, 'j'), (14, 'fl')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, 48, 'pr')
UPDATE t3 SET s = 'nvdqh' WHERE (s = 'zhxqc') OR ((s IS NOT NULL) OR ('bm' > 'nc'))
COMMIT
BEGIN
SELECT * FROM t2
UPDATE t2 SET c = 'lu' WHERE a >= -1
UPDATE t3 SET s = s || 'hmtyo' WHERE k = -27
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, -45, 'fzpy'), (29, -43, 'toca')
UPDATE t1 SET v = v - 2, name = name || 'w' WHERE id <= v
DELETE FROM t2
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 24, 'up'), (4, 3, 40, 'uwrhb'), (4, 3, 48, 'yqw')
UPDATE t3 SET s = 'w' WHERE s = 'gr'
UPDATE t1 SET name = 'cj', v = v - 9 WHERE NOT (id > -39)
SELECT k, k % -3 AS al1, k FROM t3 WHERE ((s <> 'akjil') AND ('taw' || s < 'ng')) OR ((k * 3 = -40) OR (s IS NOT NULL))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 34, 'vm')
UPDATE t1 SET v = v % -3
UPDATE t1 SET name = 'hskpx', v = v % 7
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (26, NULL), (12, 'qgymo')
SELECT a % 3, 10 AS al1 FROM t2
DELETE FROM t2 WHERE NOT (-38 <> -48)
UPDATE t2 SET n = 46
INSERT INTO t1 (id, v, name) VALUES (35, -30, 'mdmc')
UPDATE t2 SET c = c || 'xy'
SELECT v / 2 AS al0, v FROM t1 WHERE name IS NULL
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (7), (18)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (31, 38, 'yunzk'), (19, -6, 'ojd'), (6, 5, NULL)
INSERT INTO t3 (k) VALUES (3), (26)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, 32, 'zc'), (33, -40, 'foz')
DELETE FROM t1 WHERE v + 4 < 35
INSERT INTO t1 (id, v, name) VALUES (11, 47, 'cks'), (6, 47, 'xdnam'), (12, 15, 'smrys')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
SELECT * FROM t1 WHERE (id <> 46) AND (NOT ('tsexx' < 'etlwz'))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 12, NULL), (0, 5, NULL, 'gymlu'), (6, 6, 49, 'qypj')
SELECT * FROM t2 WHERE (c < c) AND (b IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (22, 'qpg')
SELECT k, k + 3 FROM t3 WHERE k >= k
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'mdcm'), (2, 5, -33, 'ff'), (6, 5, NULL, 'o')
COMMIT
BEGIN
UPDATE t2 SET n = -20, c = 'e' WHERE (NOT (a > a)) OR ((n + 7 = 18) AND (c || 'ssah' > 'zd'))
COMMIT
BEGIN
UPDATE t2 SET n = n + 7, c = 'b' WHERE b + 7 <= -20
DELETE FROM t3 WHERE s IS NOT NULL
DELETE FROM t1 WHERE v < 44
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t3
DELETE FROM t3 WHERE k <> k
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 40, 'lv')
INSERT INTO t1 (id, v, name) VALUES (-1, 1, 'lsqg'), (18, -50, NULL)
UPDATE t1 SET name = 'irz' WHERE NOT ((id > 46) OR ('x' || name <= 'm'))
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -1, 'oim')
SELECT a + 6 AS al0, n + 7 AS al1 FROM t2 WHERE (NOT (c = c)) OR ((c IS NULL) OR (a <> n))
SELECT id, name, id FROM t1 WHERE id > id
COMMIT
SELECT n FROM t2 WHERE b >= n
BEGIN
SELECT v FROM t1 WHERE v IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (-3, 9, 's')
INSERT INTO t1 (id, v, name) VALUES (38, -2, NULL), (14, 18, 'uvx')
INSERT INTO t1 (id, v, name) VALUES (16, 37, 'yfzd')
DROP TABLE IF EXISTS t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 20, 't'), (3, 4, 20, 'ar')
SELECT n, b FROM t2 WHERE NOT ((n IS NULL) AND (a > -19))
UPDATE t1 SET name = name || 'he' WHERE ((id IS NULL) OR (v - 8 > 47)) OR (name IS NULL)
UPDATE t3 SET s = 'mepq' WHERE ((s IS NULL) AND ('hwlc' > 'svvr')) AND (k <> k)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-4, -38, 'uotl')
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (11, -38, NULL), (36, -26, 'cc'), (21, -11, 'zxquo')
COMMIT
DELETE FROM t1 WHERE (NOT (id >= 33)) OR (id + 7 < -2)
BEGIN
SELECT * FROM t1
DELETE FROM t3 WHERE NOT ((s > 'hinv') OR (s || 'zqj' <= 'cvq'))
INSERT INTO t3 (k) VALUES (20), (29), (30)
DELETE FROM t1 WHERE ((id * 3 <= 24) OR (id * 3 = 19)) OR (id * 3 <> -26)
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 4, 'pxkf'), (0, 0, -28, 'qjm')
SELECT name, v + 8 FROM t1
INSERT INTO t3 (k) VALUES (0)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 3, 'obtuh'), (5, 1, -13, NULL), (1, 1, -45, 'ewr')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -19, 'bwstr'), (1, 0, -2, 'st'), (5, 6, NULL, 'ygttf')
SELECT * FROM t3 WHERE (NOT (k < k)) AND ((k IS NULL) OR (k <= k))
COMMIT
BEGIN
SELECT k, k + 6 AS al1, s FROM t3 WHERE k < 23
SELECT * FROM t3 WHERE ((s <= s) AND (k * 3 < -43)) OR (NOT (k + 1 < 10))
DELETE FROM t1 WHERE NOT (id > 18)
COMMIT
SELECT k - 8 FROM t3
BEGIN
UPDATE t3 SET s = 'oj' WHERE ('rgo' > 'o') OR (NOT (s IS NOT NULL))
SELECT a, a, b + 4 AS al2 FROM t2 WHERE (NOT (c = c)) AND (a >= -41)
DELETE FROM t3 WHERE (k IS NULL) OR ((k <= 27) OR (k <= k))
SELECT * FROM t3 WHERE s < s
DELETE FROM t3 WHERE NOT ((k IS NOT NULL) AND (k > -11))
INSERT INTO t1 (id, v, name) VALUES (14, -19, 'luz')
UPDATE t1 SET v = v - 3, name = name || 'bkx'
SELECT v FROM t1 WHERE v * 2 = 43
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = 'gwuel', n = 2 WHERE NOT (('eii' || c < 'brl') OR (c <= 'ev'))
DELETE FROM t2 WHERE (NOT (n IS NOT NULL)) OR (n IS NOT NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b FROM t2 WHERE b = -29
SELECT id % 3, v AS al1, v FROM t1 WHERE id > v
INSERT INTO t1 (id, v, name) VALUES (4, -25, 'ie'), (33, -36, 'izsy')
COMMIT
SELECT s, k, k FROM t3 WHERE NOT (k = k)
SELECT k, s FROM t3 WHERE ((k > -32) OR ('npq' > 'ckg')) AND (s = s)
UPDATE t3 SET s = s || 'tloxb' WHERE k = -12
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -7, NULL), (3, 4, 23, NULL), (4, 2, NULL, 'jmdd')
INSERT INTO t3 (k) VALUES (22), (19)
UPDATE t1 SET name = name || 'gyyz'
DELETE FROM t3 WHERE NOT (s = 'jvp')
SELECT * FROM t2 WHERE c > 'yanyl'
INSERT INTO t1 (id, v, name) VALUES (13, NULL, 'avdb')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -18, 'ofob'), (6, 5, 24, 'ccb'), (2, 6, -7, 'hxj')
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -9, 'uc'), (4, 1, 31, 'jwzdi')
UPDATE t2 SET c = 'wvqiy' WHERE ((n + 5 <= 14) OR (c IS NOT NULL)) AND (NOT ('tulb' || c <= 'bg'))
SELECT * FROM t1 WHERE name IS NULL
SELECT * FROM t2 WHERE a IS NOT NULL
UPDATE t2 SET c = c || 'm', n = 12 WHERE n > 8
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (13, 'o'), (7, 'lik')
SELECT k + 3 FROM t3 WHERE NOT ((s >= s) AND (k >= k))
INSERT INTO t3 (k, s) VALUES (30, 'lyoy')
UPDATE t1 SET v = v + 8, name = name || 'invdv' WHERE v < id
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v - 3
SELECT c, c FROM t2 WHERE NOT (c = c)
SELECT b / 2, b FROM t2 WHERE NOT (n <> n)
SELECT v % 2, id FROM t1 WHERE name = name
DELETE FROM t2 WHERE b >= a
INSERT INTO t1 (id, v, name) VALUES (1, NULL, 'gm'), (-2, 36, 'hs')
DELETE FROM t2
UPDATE t3 SET s = s || 'bux' WHERE k = k
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2
DELETE FROM t3 WHERE ((k + 6 >= 11) OR (s <= 'm')) OR (s IS NOT NULL)
DELETE FROM t3 WHERE ((k + 5 <= -38) OR (k <= k)) AND (s IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (4, 'nhju'), (19, 'jsfl')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 17, 'sdeio'), (4, 2, 42, NULL), (0, 6, NULL, 'uoj')
INSERT INTO t3 (k) VALUES (26), (29)
SELECT a + 6 AS al0, n / -3 FROM t2
DELETE FROM t1 WHERE (NOT (-14 <> -36)) AND (('b' || name < 'h') OR (name IS NOT NULL))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'wwvpf'), (8, 'h'), (9, 'u')
DELETE FROM t1 WHERE v <> id
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET n = n + 4 WHERE (n IS NOT NULL) AND (NOT (n >= b))
SELECT id, name, v + 3 AS al2 FROM t1 WHERE ((id + 7 = 3) OR (name < 'lrtqt')) AND (id > 36)
SELECT k AS al0 FROM t3 WHERE s < s
SELECT k, k, k FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE (('pkyv' >= 'jvuu') AND (c >= 'hcl')) AND ((a >= b) OR (n = a))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 38, 'wrpn')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'qewwl'), (5, 1, NULL, 'r')
COMMIT
SELECT * FROM t2 WHERE NOT (NOT (c IS NOT NULL))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k, -16 AS al1, s FROM t3
SELECT n AS al0, 35, c FROM t2 WHERE ('xpdd' || c <> 'l') OR (('xfjzu' < 'jbqpe') AND (c IS NOT NULL))
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 32, 'zlxq'), (6, 6, -1, NULL)
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t1 SET name = 'yoc', v = -49
UPDATE t1 SET v = v + 6 WHERE NOT ('eipm' || name = 'wsn')
SELECT b AS al0 FROM t2 WHERE ('ef' || c >= 'xlk') AND (n = a)
COMMIT
BEGIN
UPDATE t3 SET s = 'w' WHERE NOT (NOT (s <= 'l'))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (1, 'fjp'), (16, 'acpuu'), (7, 'vzst')
DELETE FROM t3 WHERE 'l' || s < 'm'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'e')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE name = name
SELECT id, id AS al1, v % 7 FROM t1 WHERE v >= v
INSERT INTO t3 (k, s) VALUES (29, 'awi'), (2, 'hq')
UPDATE t1 SET name = name || 'i' WHERE ((name < 'dscw') OR (name <> name)) AND ((v * 3 > 38) OR (v % 7 = -3))
UPDATE t2 SET n = n + 5
UPDATE t3 SET s = 'lnbse' WHERE ((s IS NOT NULL) AND (k >= k)) AND (('kdz' || s > 'allq') OR (k - 6 <= -35))
INSERT INTO t1 (id, v, name) VALUES (29, 4, 'faqgd'), (11, -13, 'vka')
SELECT 6, v AS al1 FROM t1 WHERE 'znmqv' || name = 'ys'
DELETE FROM t1 WHERE name IS NOT NULL
UPDATE t3 SET s = 'n'
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT name, id FROM t1
UPDATE t2 SET c = c || 'ybhr', n = 17 WHERE c IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (32, 36, 'so')
INSERT INTO t3 (k, s) VALUES (20, 'bywo'), (15, 'dlxz'), (22, 'uv')
INSERT INTO t1 (id, v, name) VALUES (7, 11, 'cbm'), (16, NULL, 'k'), (16, -2, 'pmtus')
COMMIT
BEGIN
SELECT k, k % 2 AS al1, k / -3 FROM t3 WHERE (s > 'as') AND (NOT (k > k))
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -9, 'jqcd')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -35, 'smafn')
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -38, 'pbbu')
SELECT v - 3 AS al0 FROM t1 WHERE id % 3 <= -5
DELETE FROM t2
UPDATE t3 SET s = 'vcy'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT s, k + 1, s FROM t3 WHERE NOT ((k >= k) OR (k > k))
SELECT a, n FROM t2 WHERE NOT ((37 = -28) OR (b > n))
UPDATE t1 SET name = name || 'rfkxq'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (8, -9, 'lcsh'), (38, NULL, 'pu')
SELECT * FROM t2 WHERE ((a < b) OR (c IS NULL)) OR (NOT (c <= c))
SELECT id, name FROM t1
UPDATE t2 SET n = -43 WHERE NOT (NOT (c = c))
INSERT INTO t3 (k) VALUES (6), (19), (1)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -21, 'bbb')
SELECT s, k AS al1, k - 3 FROM t3 WHERE k - 9 < 49
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (18, 'zu')
DELETE FROM t3 WHERE k = 35
SELECT * FROM t2 WHERE (NOT (a + 2 = -3)) OR ((n <= -15) OR (b + 8 = 29))
SELECT id, id, id AS al2 FROM t1 WHERE id < id
INSERT INTO t1 (id, v, name) VALUES (17, -40, 'zkd')
SELECT k, s FROM t3 WHERE (NOT (s IS NULL)) OR (NOT ('fsut' <= 'hey'))
INSERT INTO t3 (k, s) VALUES (21, 'zf'), (1, 'xz'), (0, 'ua')
SELECT b % 2 FROM t2 WHERE n > -2
SELECT id, id + 6 FROM t1 WHERE (v IS NOT NULL) AND (NOT (id > v))
SELECT * FROM t2 WHERE NOT (NOT (c >= c))
INSERT INTO t3 (k, s) VALUES (13, 'lnxff')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -37, 'mu'), (6, 6, -48, 'wrl')
SELECT name, id + 8, id FROM t1 WHERE v - 8 <= 33
INSERT INTO t3 (k) VALUES (14), (8)
SELECT name FROM t1 WHERE name = name
INSERT INTO t3 (k) VALUES (22), (27), (20)
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 24, 'jvlo'), (3, 6, NULL, 'prqle')
ROLLBACK
BEGIN
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (29, 'wq'), (2, 'qn')
SELECT * FROM t1 WHERE (name > name) OR (NOT (id <> -19))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, -2, 'jr')
SELECT * FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n % -3, c, n FROM t2 WHERE b >= n
INSERT INTO t1 (id, v, name) VALUES (16, 30, 'xe'), (7, 34, 'm'), (36, 28, 'jhgw')
INSERT INTO t1 (id, v, name) VALUES (30, 11, 'rob'), (37, 16, 'bx'), (29, 46, 'u')
UPDATE t3 SET s = s || 'ylbyn' WHERE (NOT (k >= k)) AND (k <= k)
SELECT id - 7 AS al0 FROM t1 WHERE NOT (v + 1 > 45)
UPDATE t3 SET s = 'fipuy' WHERE (s <> 'wpg') OR (('ra' < 'uzsl') OR (k - 5 <> 30))
SELECT * FROM t2 WHERE (c <= c) AND (c IS NOT NULL)
DELETE FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
ROLLBACK
SELECT c, b FROM t2
SELECT -49 AS al0, k / 3 AS al1, k / 2 AS al2 FROM t3
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, 8, 'epn'), (5, NULL, 'czqbr'), (34, 7, 'zna')
UPDATE t3 SET s = 'orbx'
SELECT 1, c FROM t2 WHERE n + 5 < 28
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k - 3, k FROM t3 WHERE s <= s
SELECT * FROM t1 WHERE (NOT (v + 6 > -3)) AND (NOT (name >= name))
UPDATE t3 SET s = 'auhlj' WHERE NOT (k < 7)
DELETE FROM t1 WHERE v % -3 > 21
INSERT INTO t3 (k, s) VALUES (30, 'iwisa'), (8, 'qp'), (25, 'u')
DROP TABLE t3
COMMIT
BEGIN
UPDATE t2 SET n = -29, c = c || 'nyzh' WHERE (b = n) AND (n IS NOT NULL)
INSERT INTO t3 (k) VALUES (11), (11)
COMMIT
BEGIN
SELECT * FROM t3 WHERE (k - 5 <> -36) OR ((s IS NOT NULL) AND (k <> 38))
SELECT name FROM t1 WHERE NOT (id <= v)
UPDATE t3 SET s = 'ly'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k - 5 AS al0 FROM t3 WHERE NOT (NOT (k IS NOT NULL))
SELECT * FROM t3
SELECT s, k AS al1, k FROM t3 WHERE ((k + 3 <= 5) AND (k + 8 <= -30)) OR ((s >= s) OR ('i' > 'sgw'))
SELECT name FROM t1
COMMIT
SELECT * FROM t2 WHERE c <> c
INSERT INTO t1 (id, v, name) VALUES (35, 8, 'ekaf'), (29, -50, 'hf')
SELECT k FROM t3
BEGIN
UPDATE t1 SET name = 'hs', v = v - 7 WHERE NOT ((v IS NULL) OR (name = name))
SELECT k AS al0, k - 5, k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -37, NULL), (1, 3, 23, 'k')
INSERT INTO t1 (id, v, name) VALUES (14, 17, 'fse'), (12, -50, NULL)
INSERT INTO t1 (id, v, name) VALUES (12, -7, 'rwkxf'), (34, 14, 'pez')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -10, 'omsm'), (5, 6, -9, 'j'), (3, 5, 33, 'uxgi')
UPDATE t1 SET name = name || 'iso' WHERE v <> id
SELECT * FROM t3 WHERE (s || 'nnmb' <= 'pe') OR (k = -46)
SELECT * FROM t2 WHERE b IS NOT NULL
SELECT n, n, b FROM t2 WHERE c > 'ymmbz'
ROLLBACK
BEGIN
SELECT k AS al0, 49 FROM t3 WHERE ((k + 4 >= 50) OR (s || 'mqwjx' <> 'lozii')) AND ((k > 42) AND ('mz' || s >= 'vr'))
SELECT a FROM t2 WHERE a <= 45
INSERT INTO t3 (k) VALUES (7)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT k, s, k AS al2 FROM t3
SELECT v AS al0 FROM t1
DELETE FROM t3 WHERE (('dtmaf' <= 'mp') AND (s IS NOT NULL)) OR ((k < k) AND (k <= k))
UPDATE t1 SET name = name || 'cyf', v = v - 8 WHERE id % -3 <= -41
SELECT * FROM t3
DELETE FROM t1 WHERE (v <= -38) OR ((name < name) OR (id > 41))
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, -8, 'yitz'), (36, 44, 'u'), (26, -19, 'syj')
UPDATE t3 SET s = s || 'h' WHERE (k <> -25) OR (k % 3 > 5)
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 13, 'jairb')
UPDATE t1 SET v = v - 5, name = name || 'ti'
UPDATE t3 SET s = 'bzse' WHERE s || 'artu' <= 'mq'
INSERT INTO t1 (id, v, name) VALUES (21, 46, 'zrnq')
COMMIT
DELETE FROM t2 WHERE ((n + 3 <= 17) OR (b <= b)) OR ((n * 2 <> -42) OR (c <> c))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 42, 'qsbyh'), (1, 4, -2, NULL)
SELECT a % 7 AS al0, a + 8 AS al1, c FROM t2 WHERE NOT (b <= -37)
SELECT * FROM t2 WHERE (c > 'pjev') OR (a IS NULL)
UPDATE t3 SET s = s || 'yh' WHERE (k + 1 < -34) AND (k = k)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, k AS al1 FROM t3
INSERT INTO t3 (k, s) VALUES (9, 'ahp'), (0, 'xm'), (25, 'ndh')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t2 WHERE (NOT (c <> 'i')) AND (NOT (c || 'bnj' >= 'xrfll'))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (27, -31, 'albp'), (36, -13, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE (k + 8 > -24) AND (NOT (s > s))
COMMIT
SELECT * FROM t1
BEGIN
SELECT name FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, k, k FROM t3 WHERE (NOT (k = -29)) AND (k * 3 <> 5)
INSERT INTO t1 (id, v, name) VALUES (-1, -29, 'ebwaz'), (-5, -19, 'bjyus')
SELECT b FROM t2 WHERE NOT (n * 3 = -20)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -10, 'i'), (1, 6, -45, NULL)
INSERT INTO t3 (k, s) VALUES (18, NULL)
COMMIT
UPDATE t1 SET v = v + 7, name = 'akgzj'
BEGIN
UPDATE t3 SET s = s || 'talc' WHERE (k <= k) AND (s = s)
INSERT INTO t3 (k, s) VALUES (23, NULL), (0, 'ceb')
UPDATE t2 SET c = 'gme' WHERE NOT ('eqs' >= 'azr')
INSERT INTO t1 (id, v, name) VALUES (-3, 27, 'r'), (22, NULL, 'bw')
DROP TABLE t3
UPDATE t3 SET s = s || 'y' WHERE NOT (NOT ('pcvox' || s > 'k'))
SELECT name FROM t1 WHERE name <= name
INSERT INTO t3 (k, s) VALUES (20, 'm'), (21, 's'), (3, 'ham')
UPDATE t2 SET c = 'ckul'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, NULL, 'nibzv'), (4, 2, 41, 'vw'), (0, 5, -27, 'fiz')
INSERT INTO t3 (k, s) VALUES (25, 'leqq')
INSERT INTO t1 (id, v, name) VALUES (2, 8, 'iez'), (35, -4, 'rpdo'), (9, 35, 'k')
UPDATE t2 SET n = n % 7, c = 'kg' WHERE c > c
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3
SELECT * FROM t2 WHERE b - 2 <> 12
SELECT * FROM t2 WHERE ((c IS NULL) AND ('e' = 'obxr')) AND ((a >= a) OR (c < c))
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (6, 'b'), (4, 'hqsxz')
SELECT * FROM t2
DELETE FROM t1
SELECT * FROM t1 WHERE (NOT (v < id)) AND (NOT (name IS NULL))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
UPDATE t1 SET v = v + 3, name = name || 'azdm' WHERE (NOT (id + 1 <= -37)) AND (NOT (id - 6 = 23))
SELECT c, b FROM t2
UPDATE t2 SET c = c || 'kgbl', n = n + 2 WHERE ((c >= 'fehwc') OR (n + 5 > 9)) AND (b > n)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE b = -12
UPDATE t1 SET v = v + 2, name = name || 'rmza'
SELECT k + 6 FROM t3
SELECT k AS al0 FROM t3 WHERE 'fkbg' <= 'hg'
UPDATE t3 SET s = s || 'vd' WHERE k IS NULL
UPDATE t3 SET s = s || 'dy' WHERE k IS NOT NULL
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b + 9 AS al0 FROM t2 WHERE b IS NULL
SELECT v + 7 AS al0, 43 AS al1 FROM t1
UPDATE t1 SET name = name || 'or', v = v % -3 WHERE NOT ((id = v) AND (name >= name))
UPDATE t3 SET s = 'xw' WHERE s = s
INSERT INTO t3 (k, s) VALUES (3, 'tttzh'), (22, NULL), (30, NULL)
ROLLBACK
BEGIN
INSERT INTO t3 (k) VALUES (9), (10)
SELECT name FROM t1 WHERE (NOT (v >= v)) OR (id <> id)
DELETE FROM t1 WHERE name <> name
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -35, 'yf'), (3, 3, 12, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 21, NULL), (0, 5, NULL, NULL)
INSERT INTO t3 (k, s) VALUES (19, 'gy'), (25, 'uui')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 9, 'y'), (6, 3, -3, 'wqjay')
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -41, 'a')
INSERT INTO t1 (id, v, name) VALUES (5, -29, 'lci')
SELECT n, b FROM t2 WHERE ((c <= c) AND (a <> -22)) OR (c <> 'si')
SELECT s, k, s FROM t3 WHERE k + 9 <= -27
UPDATE t1 SET name = 'yebjb' WHERE (id + 2 <> -2) AND (name IS NOT NULL)
DELETE FROM t2 WHERE a - 6 > -15
DELETE FROM t2
UPDATE t2 SET c = c || 'ytup' WHERE c IS NOT NULL
COMMIT
BEGIN
SELECT * FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 32, 'fmb')
UPDATE t2 SET c = c || 'btgd', n = 7
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -28, 'eqw')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (9)
SELECT k FROM t3
UPDATE t1 SET name = 'rh', v = v + 2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, 10, 'ywa'), (13, 9, 'zem'), (2, NULL, 'r')
INSERT INTO t1 (id, v, name) VALUES (25, -47, 'tqn')
INSERT INTO t1 (id, v, name) VALUES (30, -27, NULL), (21, -48, 'cn')
INSERT INTO t1 (id, v, name) VALUES (19, 5, 'i'), (14, -44, 'hjrkr'), (10, -4, 'jedde')
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 0, 'wruux')
DELETE FROM t3 WHERE k + 2 <> -40
DROP TABLE IF EXISTS t2
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT a, -39 AS al1 FROM t2 WHERE c < c
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -18, 'f')
DROP TABLE t1
UPDATE t3 SET s = s || 'iao' WHERE (k >= -29) OR ((s || 'nhf' <= 'doij') OR (k >= k))
COMMIT
SELECT n / 7 FROM t2 WHERE (NOT (n >= n)) AND ((b + 6 <> -31) AND (n > b))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (6, 'z')
DELETE FROM t2 WHERE ((44 < 9) AND (c > c)) AND (a IS NULL)
SELECT -39, s, k FROM t3 WHERE k + 4 > -17
UPDATE t2 SET c = 'aegsk', n = n - 9
INSERT INTO t3 (k) VALUES (12), (14)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 50, NULL)
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 'e')
DELETE FROM t1 WHERE (id <> id) AND ((v <= v) AND (id < -12))
DELETE FROM t2 WHERE n % 7 <> 28
DELETE FROM t1 WHERE name < name
UPDATE t1 SET name = 'srchq', v = v % -3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (12, 17, 's')
INSERT INTO t1 (id, v, name) VALUES (39, -46, 'sweb')
SELECT n / 3 FROM t2 WHERE b <= a
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -50, 'xe'), (1, 2, -14, 'fqhy')
INSERT INTO t1 (id, v, name) VALUES (30, 6, 'g'), (19, 29, 'ke')
UPDATE t3 SET s = s || 'tc' WHERE 'jzh' || s <= 'bufvt'
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -40, 'ogda'), (3, 2, -47, 'lynql')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -26, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 41, 'cijkx'), (1, 5, -46, 'q'), (0, 3, 29, 'z')
UPDATE t2 SET c = c || 'xi', n = n - 9 WHERE b = n
SELECT k, k AS al1, k - 9 AS al2 FROM t3 WHERE NOT ((k % 2 >= 32) OR (s >= s))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, 28, 'otahu'), (12, 21, 'bzg')
UPDATE t1 SET v = v - 3 WHERE (NOT (name || 'cs' <= 'l')) OR ((-50 = 44) AND (name < name))
UPDATE t2 SET n = n - 5 WHERE NOT ((c >= c) OR (c < c))
DELETE FROM t2 WHERE ((b >= -37) OR (n IS NOT NULL)) OR ((c > c) OR (c || 'krum' <> 'bt'))
UPDATE t1 SET v = v + 4 WHERE 'mco' <> 'wzzg'
UPDATE t1 SET v = v + 1 WHERE id <= v
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 23, 'q')
SELECT * FROM t1 WHERE 'cjs' = 'n'
SELECT * FROM t2
COMMIT
BEGIN
SELECT k FROM t3 WHERE k >= k
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -50, 'j'), (1, 1, -28, 'des'), (4, 2, -45, 'dngj')
SELECT id FROM t1 WHERE v <> v
UPDATE t3 SET s = s || 'wdiu' WHERE s <> s
INSERT INTO t3 (k, s) VALUES (3, 'kyqyd'), (4, 'pupxa')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k AS al0, k FROM t3
SELECT k % 3, k + 4, s FROM t3
UPDATE t1 SET v = -19 WHERE ((v >= v) OR (name IS NOT NULL)) OR (id <= id)
INSERT INTO t3 (k, s) VALUES (20, 'ugsr'), (10, 'bhcw')
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'mjt')
INSERT INTO t1 (id, v, name) VALUES (1, -49, 'xderk'), (34, -47, 'qwai')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 29, 'ec'), (1, 5, -33, 'mqma'), (2, 4, -50, 'xbun')
INSERT INTO t3 (k, s) VALUES (8, 'dxsa')
SELECT a, c, b FROM t2
UPDATE t3 SET s = s || 'hmis' WHERE k > k
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k AS al0, s FROM t3 WHERE s >= s
UPDATE t2 SET n = n % -3 WHERE a % 7 <> 41
SELECT name, id, v AS al2 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -39, 'fc'), (2, 6, NULL, 'kkqd'), (5, 3, 46, 'yv')
UPDATE t1 SET name = name || 'ks'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -42, 'e'), (6, 1, NULL, 'v'), (1, 3, 24, NULL)
SELECT id % 7 AS al0, name, id FROM t1
INSERT INTO t1 (id, v, name) VALUES (35, 5, 'bt'), (19, 11, 'ilj'), (0, NULL, 'd')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (16, -38, NULL)
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (19), (28)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t1 WHERE (id - 6 <> -6) OR ((id IS NOT NULL) AND (v + 3 > 8))
INSERT INTO t1 (id, v, name) VALUES (37, NULL, 'ipod')
ROLLBACK
SELECT id, id FROM t1 WHERE name >= 'jlys'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (25, 'qmlca')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t2 SET n = n - 2, c = c || 'w' WHERE n > n
COMMIT
BEGIN
SELECT * FROM t3 WHERE k <> 24
DELETE FROM t2 WHERE (NOT (c > c)) OR ((c > c) AND (c = c))
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (6, 'iagzj')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -11, 'zjro'), (6, 0, NULL, 'k'), (3, 3, 48, 'nav')
INSERT INTO t1 (id, v, name) VALUES (22, 8, 'p'), (32, NULL, NULL), (24, 0, 'mdw')
INSERT INTO t3 (k) VALUES (10), (30), (5)
INSERT INTO t3 (k, s) VALUES (27, 'nwfti')
UPDATE t1 SET name = 'yr', v = 26 WHERE v = 32
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE NOT (a > a)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t1 SET v = 27, name = 'oeo' WHERE (NOT (id = 41)) AND (v % 7 <> 26)
COMMIT
BEGIN
SELECT * FROM t1 WHERE NOT (NOT (name > name))
SELECT name, name, name FROM t1 WHERE (NOT (v IS NOT NULL)) OR ((name > name) AND (v < v))
INSERT INTO t1 (id, v, name) VALUES (17, -11, 'nm')
UPDATE t1 SET name = 'df'
SELECT c, n AS al1 FROM t2 WHERE c IS NULL
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (1, 'szg')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (8, 'd')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 19, 'ripg')
SELECT k AS al0, k AS al1, k FROM t3 WHERE (k < 30) AND ((s IS NOT NULL) OR (k = 32))
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (21, -22, 'wl'), (16, 3, 'i')
SELECT n - 3, n, c FROM t2
UPDATE t1 SET v = 1, name = name || 'pebmo' WHERE id <= v
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (27), (17), (9)
UPDATE t1 SET name = 'ynmer', v = v % -3 WHERE (NOT (v < v)) OR (name <= name)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 29, 'm'), (1, 6, -15, 'wp'), (4, 4, NULL, 'b')
INSERT INTO t1 (id, v, name) VALUES (11, NULL, 'on')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t3 SET s = 'vn' WHERE NOT ('tkrvj' || s < 'zjgv')
INSERT INTO t3 (k, s) VALUES (26, 'gusz'), (25, 'vef'), (17, 'bh')
INSERT INTO t1 (id, v, name) VALUES (38, 24, 'mt')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (4, NULL, 'jvru')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id + 3 FROM t1 WHERE (NOT ('dsxsb' || name <= 'd')) OR (('r' > 'sjvwo') OR (id >= v))
SELECT n AS al0 FROM t2 WHERE (n > -1) OR ((c < c) OR (b <= b))
DELETE FROM t1 WHERE (NOT (name || 'jen' >= 'a')) OR (NOT (v >= 38))
SELECT s FROM t3 WHERE (NOT (k <= 47)) AND (NOT (k > k))
UPDATE t1 SET name = name || 'iqioc', v = v % 7
DELETE FROM t1
SELECT name FROM t1 WHERE id <> id
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 29, 'x')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, -42, 'qbs')
UPDATE t3 SET s = s || 'vlb' WHERE NOT (k <> -11)
SELECT c, n AS al1 FROM t2 WHERE b - 5 <> -36
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 32, NULL), (5, 6, -25, NULL), (6, 1, -14, 'xtxij')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -15, 'omxz'), (6, 2, -24, 'wmb'), (6, 2, NULL, 'innw')
SELECT * FROM t1 WHERE id > id
UPDATE t3 SET s = s || 'kbekj'
INSERT INTO t1 (id, v, name) VALUES (3, 20, 'vmbqz')
INSERT INTO t3 (k) VALUES (19), (26)
DELETE FROM t3
COMMIT
BEGIN
DELETE FROM t3 WHERE k = k
UPDATE t3 SET s = s || 'djseu' WHERE k > k
SELECT v AS al0 FROM t1 WHERE 'okgy' || name = 'r'
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -14, 'phmf'), (0, 4, 11, 'j')
SELECT k, 25 AS al1 FROM t3 WHERE (NOT (s <> s)) AND (k = -30)
DELETE FROM t1 WHERE v <= id
INSERT INTO t3 (k) VALUES (2)
UPDATE t1 SET v = v + 3, name = 'exv' WHERE ((v + 5 > 0) AND (v >= id)) OR (v IS NOT NULL)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET v = -32, name = name || 'sbqxx' WHERE 24 <= 24
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -2, 'nl'), (6, 3, -44, 'qky'), (0, 2, 4, 'mo')
ROLLBACK
BEGIN
UPDATE t1 SET v = v + 8 WHERE (NOT (id IS NULL)) OR ((v IS NULL) AND (name <> name))
INSERT INTO t3 (k, s) VALUES (3, 'q'), (27, 'asi')
SELECT s FROM t3 WHERE (s IS NULL) OR (s IS NOT NULL)
SELECT k / 7, s, k + 9 AS al2 FROM t3 WHERE k IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 9, 'pbcq'), (4, 2, -13, 'oiweb')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (34, 45, 'teayf')
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'fwxab'
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -24, 'pjuqe')
UPDATE t3 SET s = s || 'qqxsh' WHERE (k + 8 <= -28) OR (('nwlxe' > 'tqk') OR (s IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (29, 34, NULL)
UPDATE t2 SET c = c || 'knb', n = -17 WHERE (n + 6 = -11) OR (('r' < 'fjgy') OR (c = c))
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, NULL, 'sqfg')
INSERT INTO t1 (id, v, name) VALUES (32, NULL, 'z')
SELECT v, v, name FROM t1 WHERE ((id <= id) OR (id <> -46)) OR (id <> v)
SELECT k, 8 AS al1 FROM t3 WHERE ('tlz' || s >= 'tcn') AND ((k <= k) AND (s > s))
SELECT k, k + 2 FROM t3
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (20, 'cykvq')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (6, 33, 'ui'), (-1, -13, 'zdlsq'), (20, -41, 'wfl')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 34, 'xcfk'), (0, 5, 5, 'siki'), (4, 0, 41, 'nj')
SELECT v FROM t1
UPDATE t2 SET c = 'xin' WHERE ((c < c) AND (c <= 'nby')) AND (c = c)
UPDATE t2 SET n = 34 WHERE c <> c
UPDATE t2 SET n = n - 9 WHERE c > c
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE (NOT (a > n)) OR ((a > b) AND (c IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (23, 'y')
SELECT n - 3 AS al0, b FROM t2 WHERE (a = -43) OR (NOT (n * 2 <> 47))
DELETE FROM t2
ROLLBACK
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (27, 41, 'pkg'), (22, 26, 'af'), (22, -25, 'vcbr')
BEGIN
UPDATE t1 SET v = v % 2
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 18, 'u'), (2, 1, -40, NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t2 WHERE ((n >= a) AND (n <= 43)) OR ((17 > -45) OR (b % 3 = -3))
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -13, 'ezyps')
INSERT INTO t1 (id, v, name) VALUES (8, 23, 'id'), (21, 0, 'xzmy')
SELECT * FROM t2 WHERE NOT (n - 5 >= 14)
UPDATE t2 SET c = 'k', n = -9 WHERE c < c
SELECT v, 36 AS al1, v - 3 FROM t1 WHERE NOT (id = v)
DELETE FROM t3 WHERE (s = s) OR (k > k)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT s FROM t3 WHERE k - 5 >= 33
SELECT * FROM t3 WHERE (k IS NULL) AND (NOT (s >= s))
INSERT INTO t3 (k) VALUES (9), (10)
DELETE FROM t2 WHERE (b <= b) AND (b = b)
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'rfcyk')
UPDATE t2 SET c = NULL WHERE (a * 3 <= 0) AND (n < b)
SELECT k, k % 2 AS al1 FROM t3
UPDATE t3 SET s = s || 'y' WHERE (NOT (k <> k)) OR ((s IS NULL) AND (s <= 'hllu'))
DELETE FROM t1 WHERE id % 2 <> -34
INSERT INTO t3 (k) VALUES (7), (22), (7)
UPDATE t2 SET c = c || 'd' WHERE a IS NOT NULL
SELECT name FROM t1 WHERE (v * 3 = 7) OR (id + 5 < 16)
SELECT a FROM t2 WHERE ((a > a) OR (c IS NULL)) OR (b IS NOT NULL)
COMMIT
BEGIN
SELECT name, name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -4, 'sb'), (2, 2, 7, 'l')
INSERT INTO t3 (k) VALUES (13)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (7, -9, 'olg'), (30, -11, NULL)
SELECT k, k FROM t3
SELECT k, k, k AS al2 FROM t3
DELETE FROM t3 WHERE NOT ((-24 < 11) AND (k + 1 <= -32))
DELETE FROM t2 WHERE (NOT (n >= 21)) OR ((a IS NOT NULL) AND (n + 2 = 9))
SELECT v + 6 AS al0 FROM t1 WHERE id <> id
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, 44, 'dusg'), (36, -50, NULL)
INSERT INTO t1 (id, v, name) VALUES (24, -40, 'jpt'), (0, -39, NULL), (32, 14, 'gsxf')
UPDATE t1 SET name = 'xlm', v = v % 7 WHERE name IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -29, NULL), (0, 2, NULL, 'xrm')
DELETE FROM t1 WHERE (id <> 47) AND (name <= name)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (12, NULL)
UPDATE t1 SET v = v - 6 WHERE id * 2 <> 25
DELETE FROM t1 WHERE name <= name
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, NULL, 'lkh'), (2, 6, 44, 'paz')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -1, 'weujl')
INSERT INTO t1 (id, v, name) VALUES (2, -41, 'cj'), (37, -37, 'p')
UPDATE t3 SET s = 'xt'
INSERT INTO t1 (id, v, name) VALUES (3, -18, 'g')
UPDATE t3 SET s = 'cna' WHERE s || 's' <= 'u'
SELECT s FROM t3 WHERE k % 3 = 40
INSERT INTO t3 (k, s) VALUES (18, 'obmjz'), (3, 'iw'), (2, 'xebr')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'wpd', n = n % 7
DELETE FROM t2 WHERE c <> c
SELECT name, v FROM t1 WHERE (v <= v) AND ((name || 'wrcd' >= 'vyawd') OR (v > 17))
DELETE FROM t1 WHERE (name IS NULL) OR (id - 4 < 34)
UPDATE t2 SET n = n % -3 WHERE NOT (c = c)
DELETE FROM t1 WHERE id < id
SELECT * FROM t2 WHERE b - 9 <> -36
SELECT k + 7 AS al0, s, k FROM t3 WHERE s IS NOT NULL
DELETE FROM t3
UPDATE t3 SET s = 'oj' WHERE k >= k
INSERT INTO t3 (k, s) VALUES (18, 'onjlu'), (9, 'phn'), (10, 'n')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id + 8 AS al0 FROM t1 WHERE ((name IS NULL) AND (name < name)) AND (('w' <> 'wovzz') AND (name = name))
DROP TABLE t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -27, 'm'), (4, 0, -3, 'iahr'), (0, 6, 10, 'hdsw')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT name FROM t1 WHERE id IS NOT NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 47, 'cttg'), (4, 4, -20, 'q')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (20, -45, 'go'), (21, -28, 'jdjkb'), (0, 17, NULL)
SELECT s FROM t3 WHERE NOT (NOT (s || 'j' < 'zk'))
DELETE FROM t3 WHERE ((s = s) OR (s IS NOT NULL)) AND (NOT (s IS NULL))
SELECT c FROM t2 WHERE (a + 8 >= 12) OR ('cmva' || c = 'blxx')
INSERT INTO t3 (k, s) VALUES (7, NULL)
ROLLBACK
BEGIN
DELETE FROM t2 WHERE n + 8 < 18
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT b + 7 AS al0, c, b FROM t2 WHERE c || 'tphyt' <= 'xzb'
INSERT INTO t3 (k, s) VALUES (0, 'khgbh')
DELETE FROM t1 WHERE id * 3 > -23
UPDATE t3 SET s = s || 'rfa' WHERE s <> s
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 34, NULL), (6, 5, 5, NULL)
INSERT INTO t3 (k, s) VALUES (15, 'bdiml'), (23, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -46, 'a'), (1, 3, 43, 'r'), (0, 5, 18, 'o')
INSERT INTO t3 (k) VALUES (17)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2
SELECT v / 3 AS al0, name FROM t1 WHERE id > id
INSERT INTO t1 (id, v, name) VALUES (4, 11, 'xhssi'), (17, -17, 'ndl')
DELETE FROM t3 WHERE k IS NULL
DROP TABLE IF EXISTS t3
UPDATE t3 SET s = s || 'tutxw' WHERE (s > s) AND ((-15 <> 14) AND (k <> -40))
SELECT n FROM t2 WHERE c IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (39, 47, 'iwzjy')
SELECT id, 46 AS al1 FROM t1 WHERE id - 1 > 0
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -47, 'jekt'), (0, 5, -6, 'rhbg')
COMMIT
BEGIN
UPDATE t3 SET s = 'i'
UPDATE t2 SET n = -17 WHERE a < n
UPDATE t1 SET name = name || 'iclg'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id / 2, id, v FROM t1 WHERE id >= -14
DROP TABLE t2
DELETE FROM t3
SELECT * FROM t1 WHERE (NOT ('nxuw' || name <= 'qoxz')) OR ((id <> -30) OR (name <= name))
SELECT * FROM t1 WHERE NOT (('kx' || name <= 'ipjeo') AND (v * 2 > 10))
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -10, 'mmq'), (1, 3, -45, 'g'), (2, 5, -15, 'bygsi')
SELECT name, -31 FROM t1 WHERE id IS NOT NULL
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -33, 'ueiqo'), (2, 5, 7, 'elo'), (5, 4, -39, 'jx')
UPDATE t2 SET c = 'mq', n = n - 7 WHERE NOT ((c || 'uapb' = 'fr') AND (c IS NULL))
COMMIT
BEGIN
DELETE FROM t3 WHERE ((k - 4 <> 49) AND (s = s)) AND (k < k)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -42, 'c')
SELECT name, v + 6, v FROM t1
UPDATE t2 SET n = n + 8, c = 'ozfp' WHERE c > 'wnphg'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = s || 'nkf' WHERE (NOT (k % 3 >= -39)) OR ('miala' = 'ec')
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (17, NULL, 'xay')
COMMIT
BEGIN
UPDATE t3 SET s = 'tmrdq' WHERE NOT (s IS NOT NULL)
SELECT * FROM t1 WHERE (v > v) AND ((name >= name) AND (name <> name))
SELECT * FROM t3 WHERE NOT (s || 'dblw' <= 'eh')
INSERT INTO t3 (k, s) VALUES (8, 'icadv'), (29, 'idgk'), (25, 'oy')
UPDATE t2 SET c = 'eujpp' WHERE n IS NULL
INSERT INTO t3 (k, s) VALUES (28, 'kp')
DELETE FROM t1 WHERE v < v
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'wgih')
SELECT c, b + 6 AS al1 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v + 8, name = 'rxfy' WHERE (v = -19) AND ((name < name) AND (id * 3 < 18))
SELECT * FROM t2 WHERE NOT ((b IS NULL) AND (a > n))
INSERT INTO t3 (k, s) VALUES (16, 'mnanj')
UPDATE t2 SET c = c || 'lgj', n = n + 7
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 't')
INSERT INTO t1 (id, v, name) VALUES (14, 28, NULL)
COMMIT
BEGIN
UPDATE t2 SET n = 37
UPDATE t1 SET v = -21
UPDATE t1 SET v = 33 WHERE (v * 3 <= 34) OR (NOT (-39 <= -26))
DELETE FROM t3 WHERE k > 47
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'bdyv')
SELECT id FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE k + 1 = 44
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET c = c || 'mg', n = n % 3
DELETE FROM t3
SELECT a, n, n FROM t2 WHERE NOT (n - 9 <= -45)
COMMIT
BEGIN
UPDATE t3 SET s = 'v'
SELECT k FROM t3 WHERE k >= -29
DELETE FROM t3 WHERE s IS NOT NULL
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, NULL, 'vla')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 23, 'd'), (5, 1, NULL, 'bvlg'), (1, 6, 8, NULL)
UPDATE t3 SET s = s || 'pn' WHERE NOT (s <= 'jmqx')
DELETE FROM t3 WHERE NOT ((k <= 9) OR (s || 'dcqu' <> 'rxgwg'))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET v = v - 4, name = name || 'vc' WHERE name > name
SELECT * FROM t2 WHERE NOT (c > c)
DELETE FROM t2
DROP TABLE IF EXISTS t3
SELECT * FROM t2 WHERE NOT (c || 'tnjov' <> 'iwu')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (37, NULL, 'xwjyj'), (13, 23, 'epqi')
BEGIN
DELETE FROM t2 WHERE ((a <> 49) AND (c IS NULL)) OR (c = 'oan')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (31, 32, 'ebuqg'), (17, -1, 'p')
SELECT * FROM t3
UPDATE t3 SET s = s || 'qcmg' WHERE NOT (s > 'p')
UPDATE t2 SET n = -4 WHERE c <= 'cnngf'
UPDATE t1 SET v = v - 5
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, 50, 'jrsy')
UPDATE t2 SET n = -9, c = 'ebgj' WHERE ((b IS NULL) OR (c >= c)) OR (NOT (a IS NULL))
UPDATE t1 SET v = v % 3, name = name || 'iubp' WHERE name IS NOT NULL
SELECT c, a, b FROM t2 WHERE c <> c
UPDATE t3 SET s = s || 'amvp' WHERE k <> 42
SELECT * FROM t1 WHERE v >= v
DELETE FROM t2 WHERE ((b < n) AND ('ruikq' || c < 'orsai')) OR (NOT (a >= -39))
DELETE FROM t2 WHERE a < 21
INSERT INTO t3 (k, s) VALUES (19, NULL), (18, 'bixz'), (9, 'nsg')
INSERT INTO t1 (id, v, name) VALUES (27, NULL, NULL), (25, -24, 'cfya'), (32, -11, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -34, 'fti'), (3, 3, 40, 'o')
UPDATE t2 SET n = 37 WHERE b + 6 < 18
COMMIT
DELETE FROM t3 WHERE ((k IS NULL) AND (k >= k)) OR ((k > k) OR (k <= 21))
BEGIN
SELECT * FROM t2 WHERE (n % 3 <= 50) OR ((b IS NOT NULL) OR (a >= 0))
DELETE FROM t1
UPDATE t3 SET s = s || 'pqnic' WHERE NOT (k + 5 < 22)
INSERT INTO t3 (k, s) VALUES (23, 'ktf')
SELECT c, n FROM t2 WHERE -21 < -42
INSERT INTO t3 (k) VALUES (19), (21)
INSERT INTO t1 (id, v, name) VALUES (5, 11, 'iu')
SELECT s, k + 5, k FROM t3 WHERE (s < s) OR (k < k)
INSERT INTO t3 (k, s) VALUES (6, 'q')
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'e')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 42, 'ohom')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3 WHERE NOT ((k <= k) OR (k - 2 < -15))
DELETE FROM t1 WHERE (name IS NOT NULL) AND (NOT (name || 'rbhr' <> 'dk'))
SELECT * FROM t1 WHERE ('hjkxt' = 'f') AND (('s' || name = 'xf') OR ('aptx' || name <> 'njv'))
SELECT * FROM t3 WHERE (NOT (k + 5 <> 16)) OR (k IS NULL)
SELECT * FROM t3 WHERE s IS NOT NULL
SELECT * FROM t1 WHERE (NOT (name IS NULL)) AND (v - 2 <= 5)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (18), (4), (22)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k AS al0, s, k FROM t3 WHERE (s IS NOT NULL) OR (NOT (s < s))
INSERT INTO t3 (k, s) VALUES (22, 'ajkv')
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'jcmu'), (3, 5, 17, 'jbatt'), (5, 0, 43, NULL)
SELECT s FROM t3
SELECT * FROM t2 WHERE c IS NULL
INSERT INTO t3 (k, s) VALUES (0, 'rw'), (2, 'd'), (29, 'cs')
INSERT INTO t3 (k, s) VALUES (10, 'ae')
UPDATE t3 SET s = s || 'zrxci' WHERE NOT (NOT (s IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -30, 'cbivq')
UPDATE t2 SET c = c || 'uhvi' WHERE b >= n
INSERT INTO t3 (k) VALUES (30)
SELECT * FROM t3 WHERE s = s
INSERT INTO t1 (id, v, name) VALUES (23, 30, NULL), (-2, -17, 'ndcs'), (36, -11, 'vikit')
SELECT c FROM t2
INSERT INTO t3 (k, s) VALUES (25, 'a')
SELECT name, id, v AS al2 FROM t1 WHERE 'cmq' || name <> 'le'
SELECT n FROM t2 WHERE (NOT ('y' || c <> 'gzct')) AND (a IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 34, 'vxp'), (0, 5, -14, NULL), (2, 1, -26, NULL)
COMMIT
BEGIN
SELECT n + 2, c FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1 WHERE NOT ((21 = 7) AND (name || 'hmf' = 'cvq'))
INSERT INTO t1 (id, v, name) VALUES (-1, 6, 'ar')
DELETE FROM t1
SELECT a % 7 FROM t2
SELECT b, n, b + 7 AS al2 FROM t2
SELECT c, n, b FROM t2 WHERE (n - 2 <> -28) OR (NOT (b = n))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 22, 'mgiz'), (5, 3, -7, 'pzh')
DELETE FROM t2 WHERE c IS NOT NULL
UPDATE t1 SET v = v - 5, name = 'tx' WHERE (id > -9) AND (NOT (v <> 38))
INSERT INTO t1 (id, v, name) VALUES (21, 10, 'zzka'), (10, 11, 'pyzpd')
INSERT INTO t1 (id, v, name) VALUES (21, 5, 'hjp'), (-5, -18, 'i')
INSERT INTO t1 (id, v, name) VALUES (23, -23, 'wl'), (37, -50, 'uw'), (13, NULL, NULL)
UPDATE t2 SET n = n % 2 WHERE a > n
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -46, 'o'), (6, 6, -37, 'hazm'), (5, 5, 1, 'rvj')
SELECT b + 3, c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, NULL, 'smffx')
SELECT * FROM t3 WHERE k IS NULL
DELETE FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c FROM t2
INSERT INTO t1 (id, v, name) VALUES (26, NULL, 'pxg')
SELECT * FROM t3 WHERE NOT (s >= s)
SELECT b, a, c FROM t2 WHERE NOT (n IS NULL)
SELECT b FROM t2 WHERE a >= a
DELETE FROM t3 WHERE k + 6 >= 43
ROLLBACK
BEGIN
DELETE FROM t3 WHERE 'sqns' || s > 'ysnx'
INSERT INTO t1 (id, v, name) VALUES (8, 15, 'sjn'), (21, 20, 'qzzl')
INSERT INTO t1 (id, v, name) VALUES (4, -34, NULL), (4, 0, 'on'), (35, -41, 'w')
INSERT INTO t1 (id, v, name) VALUES (20, 25, 'ahtrd')
UPDATE t1 SET v = v + 5, name = 'uqqw' WHERE (v + 9 > -9) OR (v IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (1, 'pi')
UPDATE t1 SET name = name || 'hkb'
SELECT * FROM t1
COMMIT
BEGIN
UPDATE t3 SET s = 'tf' WHERE (k IS NULL) OR (s || 'geq' > 'mc')
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'jngam')
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 2, 'tk')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (1, 'h'), (27, 'fja')
INSERT INTO t3 (k) VALUES (5), (22)
COMMIT
BEGIN
UPDATE t2 SET c = 'vpo' WHERE ((c = c) OR ('zakry' = 'aelrq')) AND (b IS NOT NULL)
SELECT c, c, a % 2 AS al2 FROM t2 WHERE (c || 'guhtc' = 'wxpj') OR ((n IS NOT NULL) AND (c || 'liei' = 's'))
DELETE FROM t1 WHERE NOT ((name || 'h' <> 'e') AND (name <> 'oossp'))
UPDATE t1 SET name = 'burm' WHERE name IS NULL
SELECT b % -3, a AS al1, b + 2 FROM t2 WHERE (a > n) OR (c || 'hys' >= 'aumts')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3 WHERE (s IS NULL) OR ((k <= k) AND (s = 'rq'))
DELETE FROM t1 WHERE ((name IS NOT NULL) OR (id < -48)) OR (NOT (v IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, 'nid'), (2, 5, 32, 'at'), (5, 4, 4, 'zez')
INSERT INTO t3 (k, s) VALUES (19, NULL), (12, 'ruuk')
SELECT c, b, n + 3 AS al2 FROM t2 WHERE NOT (NOT (c < c))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
BEGIN
UPDATE t1 SET name = name || 'kf' WHERE NOT (name <= name)
DELETE FROM t3 WHERE (('qjvl' > 'tmc') AND (k + 9 <= 12)) AND (s > s)
UPDATE t1 SET v = v - 9, name = name || 'xce' WHERE v <> 43
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (13, -22, 'nagrg')
SELECT name, id FROM t1 WHERE name < name
UPDATE t1 SET name = name || 'wfza', v = v + 1 WHERE v <= id
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, NULL, 'ppbpi'), (1, 0, NULL, 'dat')
UPDATE t2 SET c = 'ujy', n = n + 5 WHERE n IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
DELETE FROM t2 WHERE a * 3 <> -16
SELECT v, name FROM t1
SELECT name, id AS al1 FROM t1 WHERE (id >= 39) OR (id + 1 = 32)
SELECT a + 1, c FROM t2 WHERE a IS NOT NULL
SELECT id FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 39, NULL)
INSERT INTO t3 (k, s) VALUES (26, 'j'), (8, 'jnbuf')
UPDATE t3 SET s = 'vj'
SELECT id, id FROM t1
INSERT INTO t3 (k, s) VALUES (14, 'jhvtw'), (29, 'qud')
INSERT INTO t3 (k, s) VALUES (10, NULL), (7, 'nevwj')
COMMIT
BEGIN
DELETE FROM t3 WHERE k + 7 >= 3
UPDATE t1 SET name = name || 'n' WHERE name IS NOT NULL
DROP TABLE IF EXISTS t3
SELECT 42 AS al0 FROM t3
COMMIT
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, NULL, NULL), (1, 4, 37, 'y')
DELETE FROM t2 WHERE c <> 'j'
DELETE FROM t3 WHERE (k < k) OR (('a' || s < 'bth') OR ('be' = 'gsbvn'))
UPDATE t1 SET v = -35, name = name || 'o' WHERE (name <> 'r') OR ((v <= 4) OR (id > id))
SELECT name FROM t1 WHERE (v > id) AND (('yxll' || name = 'ukylg') AND (name >= 'gtpj'))
INSERT INTO t1 (id, v, name) VALUES (-5, 47, 'wqvw'), (21, -22, 'zd'), (9, -48, 'rqzof')
UPDATE t3 SET s = 'taq' WHERE k % 3 <= -12
INSERT INTO t1 (id, v, name) VALUES (26, -23, 'jg'), (24, -29, 'ykwd')
COMMIT
BEGIN
SELECT * FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE id < id
UPDATE t2 SET n = 3, c = 'hu' WHERE 'vewo' || c >= 'jmhsy'
SELECT v - 3 FROM t1
INSERT INTO t1 (id, v, name) VALUES (-5, -23, 'cet')
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -37, NULL), (2, 5, 34, 'pu'), (0, 6, -47, 'rc')
SELECT * FROM t1 WHERE 'lkepg' || name > 'vt'
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -7, 'aywfr')
SELECT k, k + 1 FROM t3
SELECT * FROM t1 WHERE (v - 4 > 15) AND ((name IS NULL) OR (3 < 37))
COMMIT
DROP TABLE IF EXISTS t3
BEGIN
DELETE FROM t2 WHERE c <= 'yrqeq'
DELETE FROM t3 WHERE -9 >= 9
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t3 WHERE s < s
DELETE FROM t3 WHERE ('mbej' > 'nspo') AND (k IS NULL)
DELETE FROM t1
SELECT name, name FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (38, -38, 'e'), (7, NULL, 'nd'), (20, 44, 'lj')
DELETE FROM t2 WHERE (NOT (a + 4 < 39)) OR ((c = c) OR (-13 <= 31))
SELECT * FROM t1 WHERE ((v <> -46) AND (32 <> -25)) AND (id IS NULL)
DELETE FROM t1 WHERE (NOT (id IS NULL)) AND (id IS NULL)
INSERT INTO t3 (k, s) VALUES (29, 'bpvn'), (10, 'h'), (16, 'p')
DELETE FROM t3 WHERE ((s <> s) AND (s || 'ebb' <= 'knoez')) AND ((s IS NOT NULL) AND (s = s))
UPDATE t2 SET c = 'avc'
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 12, 'ze'), (6, 4, -17, 'ey')
UPDATE t3 SET s = s || 'zl' WHERE k < k
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -48, 'prep'), (5, 3, -32, 'rnauu')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'ps')
COMMIT
BEGIN
SELECT * FROM t2 WHERE a >= a
DELETE FROM t3 WHERE NOT (s IS NOT NULL)
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (13, 15, 'pxll'), (32, 26, 'zboc')
SELECT 11, id, 38 FROM t1 WHERE (name IS NULL) OR ((v IS NULL) AND (id >= id))
SELECT id / 2 AS al0 FROM t1 WHERE id <> id
UPDATE t2 SET c = c || 'b' WHERE NOT (NOT (c <= 'umhgp'))
SELECT n AS al0, b AS al1, b FROM t2
SELECT id + 6, id, id % -3 AS al2 FROM t1 WHERE ((name IS NULL) AND (v * 2 >= -28)) AND ((id + 2 >= 4) OR (id = -18))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'rixl' WHERE (k < k) OR (k IS NOT NULL)
SELECT n, n + 9 AS al1, n AS al2 FROM t2 WHERE (NOT (16 = 16)) OR (b <= -47)
UPDATE t2 SET c = 'dova' WHERE (c IS NOT NULL) AND ((c || 'g' < 'acj') OR (a < a))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 23, 'pt'), (3, 0, -2, 'cfpwm'), (6, 2, 42, 'cbji')
DELETE FROM t2
DROP TABLE t2
INSERT INTO t3 (k, s) VALUES (15, 'obuzf'), (30, 'gkmvu')
DROP TABLE IF EXISTS t1
DELETE FROM t2
UPDATE t1 SET name = name || 'kjk', v = v - 2 WHERE id >= id
INSERT INTO t1 (id, v, name) VALUES (-3, 46, 'mkkp'), (13, -11, NULL)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT name, -30, id AS al2 FROM t1 WHERE (id IS NOT NULL) OR (('vj' < 'canc') OR (v < v))
DELETE FROM t2 WHERE NOT (c >= 'rtkh')
DELETE FROM t2 WHERE -47 = -41
UPDATE t2 SET c = c || 'mnr', n = -37
INSERT INTO t1 (id, v, name) VALUES (38, -6, 'slano'), (25, 38, 'i'), (9, -28, 'mdxpu')
INSERT INTO t3 (k) VALUES (9)
COMMIT
SELECT * FROM t1 WHERE v % -3 < -41
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT k AS al0, k, k % 2 FROM t3 WHERE ((s IS NOT NULL) AND (s IS NULL)) AND (NOT (k <> k))
DELETE FROM t1
UPDATE t2 SET c = 'fivh'
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 15, NULL), (1, 0, -49, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 4, NULL), (4, 1, 5, 'yyxwf')
DELETE FROM t1 WHERE (v > v) AND (id + 2 <= -19)
SELECT s, 46 AS al1, k FROM t3 WHERE NOT ((k * 3 = -21) OR (k <= 38))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1
INSERT INTO t3 (k) VALUES (28), (27), (30)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -14, 'w'), (0, 5, 48, 'dninw')
SELECT * FROM t3 WHERE ((k <> k) OR (k = k)) OR (k <= -16)
SELECT k, k + 2, s FROM t3
SELECT * FROM t3 WHERE 'tvtlg' || s > 'hy'
SELECT -45 AS al0 FROM t1 WHERE ((v <= id) OR (id < -37)) AND ((name < name) OR (v IS NULL))
SELECT * FROM t3 WHERE k < k
SELECT n, c, b FROM t2
SELECT b / 7 FROM t2
COMMIT
SELECT s, k - 6 FROM t3 WHERE k >= -45
DROP TABLE t3
DELETE FROM t1 WHERE NOT (name > name)
DROP TABLE t2
INSERT INTO t3 (k, s) VALUES (18, 'phpol'), (23, 'myls'), (19, 'ojckq')
BEGIN
INSERT INTO t3 (k, s) VALUES (9, 'v'), (4, 'pc'), (3, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = 'gioz'
UPDATE t2 SET c = 'th' WHERE NOT (a * 3 < -3)
SELECT name, name, v FROM t1 WHERE (id <= id) AND (NOT (v >= 44))
INSERT INTO t1 (id, v, name) VALUES (4, -14, 'je'), (31, 16, 'phnvm'), (16, -4, 'oqa')
INSERT INTO t1 (id, v, name) VALUES (7, -18, 'abn'), (8, 13, 'dojnp'), (13, 13, 'fhz')
SELECT id + 5 AS al0, v, v / 7 AS al2 FROM t1 WHERE v <> id
SELECT * FROM t2 WHERE (b - 1 > -32) OR (NOT (c <> 'mwa'))
SELECT * FROM t3
SELECT c, b FROM t2 WHERE (NOT ('rgcft' <> 'sxq')) OR (47 <= 11)
ROLLBACK
BEGIN
SELECT name, v AS al1 FROM t1
INSERT INTO t1 (id, v, name) VALUES (36, 48, 'hjrid'), (18, -38, 'qal'), (-4, 25, 'sj')
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'ebkpz'), (5, 0, -24, 'oab')
DELETE FROM t2 WHERE n >= n
SELECT * FROM t1 WHERE id >= -4
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 40, 'igk'), (1, 3, 34, 'xy')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 22, NULL), (3, 5, 25, 'bvcy')
UPDATE t1 SET v = v % 2, name = 'c' WHERE ((name = 'biou') AND (id * 3 <> 14)) AND (NOT (v <= -8))
UPDATE t3 SET s = s || 'doe'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT v FROM t1 WHERE id > -18
DELETE FROM t2 WHERE NOT ('dlx' || c > 'x')
INSERT INTO t1 (id, v, name) VALUES (31, -47, NULL)
COMMIT
BEGIN
SELECT 31, id, v FROM t1 WHERE ((id IS NOT NULL) OR (name IS NOT NULL)) AND (v IS NULL)
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (19, 31, 'v'), (23, -46, 't')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT name, id FROM t1 WHERE name = name
INSERT INTO t3 (k, s) VALUES (24, 'z')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id AS al0 FROM t1
INSERT INTO t3 (k) VALUES (12), (10), (21)
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -30, 'qmvl'), (4, 4, -42, 'cbf')
INSERT INTO t3 (k, s) VALUES (6, 'poit'), (0, 'vh'), (14, 'uombs')
UPDATE t1 SET v = v - 1 WHERE id >= id
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'ygke'), (26, 24, NULL)
DELETE FROM t2 WHERE 'gdwf' = 'p'
DELETE FROM t1
DELETE FROM t2
SELECT b, a + 3 FROM t2 WHERE b >= -4
SELECT id AS al0, v + 1 AS al1, id FROM t1
INSERT INTO t3 (k, s) VALUES (28, 'kqlq')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id + 1 AS al0, id FROM t1 WHERE v = -39
UPDATE t1 SET v = v + 8, name = name || 'lkruk' WHERE 'saew' || name > 'ppe'
SELECT v FROM t1
DELETE FROM t3 WHERE (NOT (s <> s)) OR ((s <> s) AND (k = k))
SELECT name, v + 9 AS al1 FROM t1 WHERE NOT (v % -3 > -2)
SELECT c, b AS al1 FROM t2 WHERE b % -3 >= -8
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (36, -12, 'ytl'), (1, -43, 'p')
COMMIT
BEGIN
SELECT k - 9, s, s FROM t3
SELECT b AS al0 FROM t2 WHERE c IS NULL
COMMIT
SELECT id AS al0, v / 3 FROM t1 WHERE (NOT (v * 3 > -40)) AND ((id - 7 >= 39) OR (name = name))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT name FROM t1 WHERE -11 <= 26
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 14, 'p')
INSERT INTO t3 (k, s) VALUES (16, 'rvyf'), (5, 'jkek')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, NULL, 'xrli'), (3, 4, 24, 'wpxw')
DELETE FROM t3 WHERE NOT ((k + 4 < 13) AND (k = k))
INSERT INTO t3 (k, s) VALUES (26, 'a'), (27, 'x')
DELETE FROM t2 WHERE (n > a) AND ((n IS NOT NULL) AND (c IS NULL))
SELECT b - 7 AS al0, b, b FROM t2 WHERE ((c = 'xvbb') OR (a + 7 > -23)) OR (('oefbx' < 'hxvfw') AND (18 = -27))
COMMIT
DELETE FROM t3 WHERE NOT (s IS NOT NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -45, 'ojdcr'), (2, 1, -43, 'apqhd'), (5, 1, -18, 'e')
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -47, 'ks')
SELECT v - 5, id AS al1 FROM t1
UPDATE t1 SET v = v + 5 WHERE name || 'cff' < 'pk'
SELECT a / 2 AS al0 FROM t2 WHERE NOT (c <= c)
UPDATE t2 SET c = c || 'cv' WHERE NOT (('n' || c >= 'tnqm') AND (c <= c))
SELECT v FROM t1
COMMIT
BEGIN
SELECT b AS al0, n + 5 FROM t2 WHERE c > c
INSERT INTO t3 (k) VALUES (14)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE ((id - 8 < 1) OR (name > name)) AND ((v IS NOT NULL) AND (name < name))
UPDATE t2 SET c = c || 'swxb'
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -33, 'yvt')
SELECT 34 AS al0, v FROM t1
UPDATE t2 SET n = n - 9 WHERE NOT (NOT (a >= b))
SELECT c FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (15), (7), (28)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 42, NULL), (5, 6, -42, 'mxsqc')
SELECT * FROM t2 WHERE n IS NULL
SELECT c FROM t2 WHERE ((n % -3 = -26) AND (a IS NOT NULL)) OR ((n < 28) AND ('cb' || c = 'byulc'))
UPDATE t1 SET name = 'yw', v = -47 WHERE id >= id
UPDATE t3 SET s = s || 'cuu' WHERE k < k
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -46, 's'), (0, 0, -27, 'tak')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t1 WHERE v <= id
INSERT INTO t1 (id, v, name) VALUES (23, 43, 'lybch'), (21, -41, 'bdkm'), (33, -33, 'ssb')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (32, -13, 'ocv')
INSERT INTO t3 (k, s) VALUES (22, NULL), (18, 'o')
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -30, 'oc')
DELETE FROM t3
UPDATE t1 SET v = v + 6
SELECT name FROM t1 WHERE name IS NULL
SELECT c, n, a FROM t2 WHERE c IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE ((v <= v) AND (id * 2 <= 32)) OR (NOT ('a' <> 'xk'))
DELETE FROM t2 WHERE (c || 'xhsmp' <> 'r') AND ((c IS NOT NULL) AND (4 > 43))
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -49, 'sylf')
SELECT * FROM t2 WHERE (c || 'ft' <= 'rnzl') OR ((b + 3 = -36) AND (c || 'u' > 'p'))
SELECT k FROM t3 WHERE s >= s
SELECT s, s FROM t3 WHERE k >= -41
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, 'max'), (2, 2, 9, 'addpj'), (1, 0, 20, NULL)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -17, NULL), (3, 0, 30, 'd')
SELECT c FROM t2 WHERE (b < -34) OR (n < 31)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -8, NULL), (4, 4, 35, 'bs'), (5, 3, -37, 'e')
BEGIN
SELECT a % 3 FROM t2 WHERE NOT (NOT ('vgpjv' || c <> 'qi'))
INSERT INTO t1 (id, v, name) VALUES (35, -36, 'etewc'), (7, -43, 'lx'), (35, 11, 'd')
COMMIT
BEGIN
SELECT c FROM t2
UPDATE t3 SET s = 'dqo' WHERE NOT (NOT (k IS NULL))
UPDATE t3 SET s = s || 'n' WHERE (k > 12) OR (('rxb' || s > 'cuf') OR (s > s))
INSERT INTO t1 (id, v, name) VALUES (33, 37, NULL)
DELETE FROM t1 WHERE (NOT (name < name)) OR (NOT (name >= name))
COMMIT
BEGIN
SELECT b / 2 AS al0 FROM t2 WHERE ((b IS NOT NULL) AND (a < a)) OR ((a < b) OR (b <> n))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (9, -5, 'ngx'), (38, 7, 'owc'), (29, -8, 'txcc')
UPDATE t3 SET s = s || 'scqm' WHERE k IS NOT NULL
SELECT k FROM t3 WHERE (NOT (k <= -46)) AND (s IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (16, 'c'), (2, 'eumk')
SELECT v, name FROM t1 WHERE NOT (id * 2 > 2)
INSERT INTO t3 (k, s) VALUES (4, 'hfqu')
SELECT k + 7, s FROM t3
SELECT v AS al0, v + 5 FROM t1 WHERE (NOT ('ib' || name <> 'rdyy')) AND ((v IS NULL) AND (id <= id))
UPDATE t2 SET c = 'fkmi' WHERE (a >= n) OR ((c IS NOT NULL) AND (c IS NULL))
COMMIT
SELECT -2 AS al0, a FROM t2
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, NULL, 'im'), (27, 37, 'wzcq')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, 12, 'k')
SELECT b, b - 6 AS al1, a + 5 FROM t2 WHERE (c < c) OR ((b * 3 <> -15) AND (c >= c))
UPDATE t1 SET v = v % 7 WHERE (name <= 'otq') AND (id - 4 >= 6)
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 20, 'l')
UPDATE t3 SET s = 'cqxuz'
INSERT INTO t3 (k, s) VALUES (16, 'ssl')
SELECT c FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t2 WHERE ((n < 16) OR (n % 7 < -21)) AND (c <= c)
SELECT k, s, k FROM t3 WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 39, 'apq'), (6, 5, -32, 'y'), (2, 5, -31, NULL)
DELETE FROM t2 WHERE ((c IS NOT NULL) OR (b IS NOT NULL)) AND (('zq' || c > 'paxnh') AND (a >= 34))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'tnyd'), (4, 2, -38, 'zfg'), (3, 2, -37, 'yxn')
SELECT * FROM t3 WHERE s IS NULL
UPDATE t1 SET name = 'a', v = v + 7 WHERE 'psfhw' = 'gaxy'
UPDATE t1 SET name = 'qcymx' WHERE name > 'wjqpl'
SELECT k + 2 AS al0, k / 7 FROM t3 WHERE s IS NOT NULL
COMMIT
SELECT a, c, b - 8 FROM t2 WHERE b + 8 <= -2
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 42, 'nskma')
SELECT n + 2 FROM t2
INSERT INTO t3 (k, s) VALUES (9, 'spq'), (23, 'mxib'), (9, 'gh')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET name = name || 'zup' WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (19, 17, 'r')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT a, n + 3 AS al1, n FROM t2
SELECT s FROM t3 WHERE 'jggr' > 'j'
SELECT * FROM t2 WHERE a <> b
SELECT n, a, b AS al2 FROM t2 WHERE b + 4 > 6
SELECT v / 2 AS al0, name, id FROM t1 WHERE id * 2 < -7
UPDATE t2 SET c = 'efkm' WHERE (NOT (n + 5 = 1)) AND (NOT (b <= a))
COMMIT
SELECT b, a FROM t2 WHERE NOT (c IS NULL)
UPDATE t2 SET n = -32 WHERE ((n <= a) AND (n >= -28)) OR ((c > c) OR (a + 7 > -3))
BEGIN
SELECT a + 1 AS al0 FROM t2
INSERT INTO t3 (k, s) VALUES (4, 'lg'), (19, 'qevsq'), (8, 'taiux')
SELECT * FROM t1 WHERE (NOT (name > name)) OR ('w' >= 'l')
UPDATE t1 SET name = 'h'
UPDATE t3 SET s = 'gqe'
INSERT INTO t1 (id, v, name) VALUES (17, 49, 'gfeqd')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (35, -8, 'bqn'), (0, 9, 'wgp')
BEGIN
SELECT k FROM t3 WHERE (k < k) AND ((s >= s) AND ('ham' || s < 'qc'))
INSERT INTO t1 (id, v, name) VALUES (19, -20, NULL), (16, 17, 'id'), (36, 42, 'poh')
INSERT INTO t3 (k, s) VALUES (18, 'hq')
INSERT INTO t3 (k) VALUES (23), (0), (3)
UPDATE t2 SET n = n + 4 WHERE NOT ((n + 2 < 20) AND (a - 4 <= 19))
SELECT 20 AS al0, b AS al1, c FROM t2
DELETE FROM t3
UPDATE t1 SET v = v + 1, name = 'dujur'
INSERT INTO t1 (id, v, name) VALUES (27, -41, 'yq'), (-1, NULL, 'me')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 34, NULL), (3, 6, NULL, 'wffl'), (0, 3, -24, NULL)
DELETE FROM t3 WHERE NOT (k IS NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 20, 'elqqy'), (1, 5, -2, 'ajil')
INSERT INTO t1 (id, v, name) VALUES (29, 28, 'ddndi'), (28, 7, 'tanf')
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET c = 'w' WHERE (c IS NULL) OR ((b < n) AND (a >= n))
UPDATE t3 SET s = s || 'rfg' WHERE (s = s) OR ((s <> s) OR (k * 2 <> 45))
SELECT k AS al0, k AS al1, k FROM t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT name, v AS al1, v FROM t1 WHERE ((id = -31) AND (id < v)) OR ((name IS NOT NULL) AND (v = v))
SELECT id % 3 AS al0, v / 3 FROM t1 WHERE NOT (NOT (v > id))
UPDATE t1 SET name = name || 'qdnsw', v = v - 9
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = n - 9 WHERE NOT (a % -3 > -28)
INSERT INTO t3 (k) VALUES (2), (5), (25)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4, name = 'r' WHERE 16 <= 14
UPDATE t3 SET s = 'bqmg' WHERE (k < 16) AND ('itfpn' <> 'ux')
SELECT c, b FROM t2
INSERT INTO t3 (k, s) VALUES (29, 'rhcy'), (7, 'aiz'), (18, 'xiuqh')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (27, 'ad')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (40, 19, 'paop')
DELETE FROM t2 WHERE ((n <> n) OR (b IS NOT NULL)) OR ((a < a) OR (c || 'vc' >= 'tm'))
DELETE FROM t2
SELECT * FROM t1
ROLLBACK
BEGIN
UPDATE t1 SET name = name || 'uzgc', v = v - 9
UPDATE t2 SET n = n % -3 WHERE (10 <= 39) OR ((c IS NULL) AND ('mzmws' >= 'zseku'))
UPDATE t2 SET c = c || 'yb', n = n - 3 WHERE c >= c
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -10, 'kwl'), (4, 3, NULL, 'awah'), (2, 4, NULL, 'cemaf')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 15, 'bcw')
SELECT * FROM t3 WHERE ((k - 4 = 47) AND (k <= -27)) OR ('is' <= 'agor')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -31, 'wgmb'), (2, 0, 28, NULL)
BEGIN
DELETE FROM t1 WHERE (NOT (name >= 'z')) OR ((name <= 'raopw') OR (name >= 'w'))
SELECT b AS al0, a, 39 FROM t2 WHERE NOT ((c <> c) AND (n <= -5))
COMMIT
BEGIN
SELECT c, c FROM t2 WHERE c <> c
INSERT INTO t3 (k) VALUES (7)
UPDATE t1 SET v = v % 2, name = 'vjv' WHERE -41 <= -18
INSERT INTO t1 (id, v, name) VALUES (27, -46, 'vgi'), (-5, 3, NULL), (0, -18, 'if')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -36, 't'), (2, 2, -41, 'tlsct')
COMMIT
BEGIN
SELECT * FROM t3 WHERE k IS NOT NULL
INSERT INTO t3 (k) VALUES (22), (24)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -43, 'ekudj'), (0, 6, 0, 'voc')
UPDATE t3 SET s = s || 'h' WHERE k >= k
SELECT * FROM t3 WHERE ((s = s) OR (k * 3 > -43)) AND (k = 24)
INSERT INTO t1 (id, v, name) VALUES (20, 44, 'qm'), (31, 13, 'esexr'), (22, -29, 'slvtn')
INSERT INTO t3 (k, s) VALUES (2, 'qslz'), (25, 'fgzy'), (22, 'lb')
INSERT INTO t1 (id, v, name) VALUES (-5, 31, 'j')
SELECT * FROM t3 WHERE k % -3 <> -1
INSERT INTO t1 (id, v, name) VALUES (8, 38, 'ak'), (-2, -43, 'hkns')
DELETE FROM t3 WHERE (k = k) AND (('y' || s = 'brvx') AND (k = 19))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (19, NULL)
UPDATE t3 SET s = s || 'wuzn' WHERE (k <= -8) AND ((k + 6 >= 34) OR (s <> s))
DELETE FROM t3 WHERE (k < 28) OR ((k IS NULL) AND (k < 47))
UPDATE t3 SET s = 'ij'
DELETE FROM t2 WHERE ((c <= c) OR (-1 <= 46)) OR (NOT (b + 5 <= -20))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE k - 5 > -46
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -47, 'ufmb'), (1, 2, -25, 'g')
UPDATE t2 SET c = c || 'cruda' WHERE NOT (c IS NOT NULL)
COMMIT
DELETE FROM t2 WHERE NOT ((a + 1 <= 49) OR (a < -19))
UPDATE t3 SET s = 'fppn' WHERE NOT ('wykm' <= 'i')
BEGIN
SELECT * FROM t3 WHERE (s IS NULL) OR (NOT ('r' > 'ao'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DROP TABLE IF EXISTS t2
SELECT * FROM t2 WHERE c < c
UPDATE t3 SET s = s || 'uqk' WHERE k <> k
SELECT s FROM t3 WHERE ((k + 2 >= -19) OR ('mii' || s > 'kes')) OR ((s <= 'x') OR ('hvws' || s <= 'mo'))
SELECT b, 0 AS al1 FROM t2 WHERE (NOT (c = 'hamrk')) AND ((-46 <= -32) AND (b + 3 <> -13))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 43, 'jl'), (0, 0, -9, NULL)
SELECT n, a FROM t2
UPDATE t3 SET s = 'ctm' WHERE k IS NULL
DELETE FROM t2
SELECT * FROM t2
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -6, NULL), (5, 1, 23, NULL)
UPDATE t1 SET name = name || 'nv', v = -49 WHERE id <> v
SELECT id - 3 FROM t1 WHERE ((name IS NULL) OR ('sdbe' > 'i')) OR ((v >= -2) AND (id >= -21))
BEGIN
UPDATE t3 SET s = s || 'zy'
UPDATE t2 SET c = 'dg', n = n + 1
SELECT k / -3 FROM t3 WHERE NOT ('lpbrv' <> 'vrk')
SELECT a % -3 FROM t2 WHERE b = -18
UPDATE t3 SET s = 'qnr' WHERE 'yds' || s = 'qbkyg'
INSERT INTO t3 (k, s) VALUES (15, 'vff')
UPDATE t2 SET c = c || 'opt' WHERE n <= 34
COMMIT
BEGIN
UPDATE t3 SET s = s || 'lkn' WHERE s <> s
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k) VALUES (9), (30)
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -5, NULL), (2, 1, -18, 'nhtfk')
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k) VALUES (3)
UPDATE t1 SET v = v % 3, name = 'mxeh' WHERE name IS NOT NULL
DROP TABLE t2
SELECT * FROM t1
COMMIT
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -10, NULL)
SELECT n FROM t2
SELECT * FROM t1 WHERE v + 5 > -34
INSERT INTO t1 (id, v, name) VALUES (26, -9, 'd'), (2, NULL, 'ci'), (35, -40, 'xvke')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 21, 'irc'), (6, 4, -2, 'lwv'), (4, 0, -6, 'm')
SELECT n + 1 AS al0, n FROM t2 WHERE c || 'pe' <= 'xz'
DROP TABLE IF EXISTS t3
INSERT INTO t3 (k, s) VALUES (30, 'qwf')
UPDATE t2 SET c = 'agjkj', n = n - 1
DROP TABLE IF EXISTS t3
COMMIT
BEGIN
SELECT k, k - 3 AS al1, k FROM t3 WHERE NOT ((s > s) AND (k - 3 < 7))
UPDATE t3 SET s = 's' WHERE ((k IS NOT NULL) AND (39 < 27)) AND ((s > 'igfch') AND (k <> -18))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'lngs'), (5, 5, -34, NULL), (2, 3, -1, 'iklay')
INSERT INTO t3 (k, s) VALUES (7, 'klq'), (1, 'zytpd'), (26, 'lrk')
SELECT k + 4 AS al0, s, k / -3 FROM t3 WHERE (NOT (k >= -24)) OR (k = -49)
SELECT v FROM t1 WHERE v < 8
COMMIT
BEGIN
DELETE FROM t1 WHERE (NOT (name IS NOT NULL)) OR (NOT (v <= id))
UPDATE t2 SET n = n % 3, c = 'wdl'
SELECT id AS al0, v / 3 AS al1, v FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -48, 'o'), (4, 0, NULL, 'wt'), (1, 6, 25, 'rl')
ROLLBACK
BEGIN
INSERT INTO t3 (k) VALUES (7)
DELETE FROM t2 WHERE c > c
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'fynru'), (17, -42, 'uwvp'), (14, 29, 'vsw')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 42, NULL)
INSERT INTO t1 (id, v, name) VALUES (23, -48, 'ihg')
COMMIT
INSERT INTO t3 (k, s) VALUES (17, 'kqq')
SELECT * FROM t1 WHERE name >= name
BEGIN
SELECT * FROM t1 WHERE id + 9 > 42
INSERT INTO t1 (id, v, name) VALUES (7, 6, 'ru'), (17, 19, 'amfzf'), (18, -43, 'sxsn')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2
COMMIT
DELETE FROM t1 WHERE name IS NOT NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (19, NULL), (5, 'p'), (14, 'mmucl')
INSERT INTO t3 (k, s) VALUES (2, 'eqmv'), (0, 'dzud')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -5, 'krsg'), (6, 4, -30, 'cm'), (2, 2, -5, 'xsw')
INSERT INTO t1 (id, v, name) VALUES (23, NULL, 'e'), (22, NULL, 'jorc'), (-2, 9, 'uv')
SELECT * FROM t2 WHERE n = n
INSERT INTO t1 (id, v, name) VALUES (-1, -5, 'd'), (8, 34, 'en'), (14, 28, 'eog')
UPDATE t2 SET n = n % -3, c = 'fcdue' WHERE a < 41
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 17, 'bdce'), (6, 5, -24, 'eiqjo')
UPDATE t2 SET n = 32, c = c || 'l' WHERE NOT (NOT (b = b))
SELECT n FROM t2 WHERE c <= 'm'
DELETE FROM t3 WHERE ((k IS NOT NULL) AND (s < s)) OR (-4 = -46)
INSERT INTO t1 (id, v, name) VALUES (14, 11, 'owx'), (12, 41, 'pfajn')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (6, 37, 'gnsx'), (14, 6, NULL), (16, -37, 's')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = name || 'at' WHERE (id IS NOT NULL) AND (name < 'uy')
UPDATE t2 SET c = 'upfo', n = n + 2 WHERE NOT (b = b)
INSERT INTO t3 (k) VALUES (20), (12), (15)
UPDATE t1 SET v = 0, name = name || 'zotf' WHERE NOT ((v > id) AND (id >= id))
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'h' WHERE NOT (k = k)
UPDATE t2 SET n = n - 9, c = 'jtj' WHERE a >= b
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, 'xo')
UPDATE t1 SET v = v % 2
SELECT b, b % 3 FROM t2 WHERE (a = b) AND (c = 'cz')
DROP TABLE IF EXISTS t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, NULL, 'uzy')
DELETE FROM t3 WHERE ((s >= s) OR ('m' <> 'uc')) AND ((k IS NULL) AND (k IS NOT NULL))
DELETE FROM t2 WHERE ((c < 'thq') AND (b IS NOT NULL)) OR ((c = c) OR (n + 6 <= 6))
UPDATE t2 SET n = n + 6
SELECT id / 7 AS al0, id FROM t1 WHERE name > 'd'
SELECT a AS al0, n FROM t2 WHERE 'uaov' || c >= 'ss'
SELECT id FROM t1 WHERE v < v
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (20, NULL), (4, 'frrxc'), (26, 'vt')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, NULL, 'lsrq')
DELETE FROM t1 WHERE v > 3
INSERT INTO t3 (k) VALUES (3)
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 49, 'y'), (3, 6, 36, 'zleh'), (6, 2, -41, 'm')
DELETE FROM t1 WHERE ('v' || name <= 'qif') OR ((v <> 32) OR (id >= 5))
INSERT INTO t3 (k, s) VALUES (16, 'kgii')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -26, 'id')
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'l' WHERE k <> 24
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, NULL, 'hdz'), (2, 6, -41, 'qzirx')
UPDATE t2 SET c = c || 'iovpz', n = 5 WHERE (NOT (c = 'c')) AND ((b < 37) AND (c >= c))
INSERT INTO t1 (id, v, name) VALUES (14, -14, 'zzn'), (3, NULL, 'y'), (22, 43, 'rmg')
UPDATE t1 SET name = name || 'c', v = 15 WHERE NOT ((name > name) OR (v IS NULL))
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'mrmcq'), (6, 25, 'g')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'ezba', v = v + 5
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, -9, 's'), (24, 0, NULL)
UPDATE t3 SET s = 'upoeq' WHERE 'p' || s >= 'mo'
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 26, 'ni')
DELETE FROM t3
SELECT k + 9 AS al0, k, k FROM t3
SELECT c, a AS al1, 43 FROM t2
SELECT v / 3, v % 7 AS al1, name FROM t1
DELETE FROM t1 WHERE v - 3 >= -24
INSERT INTO t1 (id, v, name) VALUES (0, -42, NULL), (17, -21, 'wlpd'), (21, -25, 'v')
INSERT INTO t3 (k, s) VALUES (25, 'r'), (26, 'wao')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE n IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 0, 'ykl'), (5, 6, -39, 'vi')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -23, 'evzf'), (4, 1, 11, 'znll'), (4, 1, -21, 'imoi')
INSERT INTO t1 (id, v, name) VALUES (27, 50, 'a'), (30, -22, 'vnyy')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT v, name, name FROM t1 WHERE id = -5
UPDATE t2 SET c = 'bzhrn' WHERE NOT ((n <= n) AND (c > c))
DELETE FROM t1
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t1 (id, v, name) VALUES (18, 35, 'icjir'), (34, NULL, 'bci'), (20, -39, 'rbvmv')
INSERT INTO t3 (k, s) VALUES (9, 'ieq'), (5, 'bxo')
INSERT INTO t1 (id, v, name) VALUES (14, -31, 'g'), (32, 42, 'h'), (11, 24, 'fp')
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'wky'), (16, 12, 'gqi')
SELECT * FROM t3 WHERE (NOT (k <> -33)) AND ((k <= 15) AND (k >= -28))
UPDATE t3 SET s = s || 'jm' WHERE ((s = s) OR (k >= k)) OR ((k <> 33) AND (k >= -44))
UPDATE t3 SET s = 'nqlv' WHERE s || 'lpss' > 'mhl'
COMMIT
BEGIN
SELECT id, id, id - 3 FROM t1
COMMIT
UPDATE t2 SET c = c || 'tufff', n = n + 1 WHERE n + 4 <= -25
BEGIN
UPDATE t2 SET c = c || 'krth', n = n - 3
INSERT INTO t3 (k, s) VALUES (25, 'bsq')
SELECT id, name, id + 8 AS al2 FROM t1 WHERE v < v
SELECT k - 7 AS al0, k % -3 AS al1 FROM t3
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (10, 'pzosk'), (28, 'f'), (8, 'ybjyi')
DELETE FROM t3 WHERE NOT (k IS NULL)
UPDATE t2 SET n = n % 2 WHERE NOT (c >= c)
COMMIT
BEGIN
UPDATE t1 SET v = v % 7 WHERE NOT ((v > id) OR (name <> name))
SELECT * FROM t3 WHERE k IS NOT NULL
SELECT c FROM t2 WHERE NOT (n - 1 > 8)
SELECT k AS al0, s, k + 8 FROM t3 WHERE k < k
SELECT v, v, v FROM t1
UPDATE t3 SET s = s || 'tqmy' WHERE NOT ((k = -24) AND (k % 3 < -38))
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 46, NULL), (4, 6, 35, 'cfpd'), (3, 3, 0, 'jmrvl')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'tivd' WHERE (k >= k) AND ((k * 3 <= 27) AND (s > s))
SELECT k, k AS al1, k - 1 FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = s || 'l' WHERE ((k <= 31) AND (s <= s)) OR (s IS NULL)
DELETE FROM t2 WHERE 'dbfg' > 'bfvq'
INSERT INTO t3 (k, s) VALUES (28, 'dk'), (4, 'oj')
SELECT n, n AS al1, a FROM t2
SELECT name FROM t1
SELECT a, n, a % 7 AS al2 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (27), (8), (28)
SELECT k AS al0 FROM t3 WHERE k <> k
SELECT k / 2, k, k FROM t3
INSERT INTO t1 (id, v, name) VALUES (28, -42, 'ip'), (13, 21, 'tsjn')
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (28, 'dm'), (20, NULL), (1, 'bfwji')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 45, 'afcvm')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
BEGIN
SELECT * FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DROP TABLE IF EXISTS t1
SELECT k AS al0 FROM t3 WHERE k = k
COMMIT
BEGIN
DELETE FROM t3
SELECT v FROM t1 WHERE id >= -28
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 36, 'ycag'), (5, 1, -48, 'hr'), (4, 4, NULL, 'o')
SELECT k AS al0, k, k / -3 FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT k AS al0, k FROM t3 WHERE ('brscg' || s = 'utde') AND ((s IS NULL) AND (k IS NULL))
SELECT k / -3 AS al0, k AS al1 FROM t3 WHERE (NOT (k < -23)) OR (k IS NOT NULL)
SELECT s, k / 3 FROM t3 WHERE 'oktz' || s <> 'usro'
DELETE FROM t3 WHERE ((k > 9) AND (s IS NULL)) AND (k IS NOT NULL)
INSERT INTO t3 (k) VALUES (19), (27)
DELETE FROM t2
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (12, 'vpvbj')
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'uahqk'), (2, 2, 'zecp')
INSERT INTO t1 (id, v, name) VALUES (19, 5, 'ncwgp'), (8, 3, 'dh'), (36, NULL, NULL)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (23), (18)
DROP TABLE IF EXISTS t1
UPDATE t2 SET n = n - 4, c = 'wldrf' WHERE c IS NOT NULL
COMMIT
UPDATE t2 SET c = c || 'ppf', n = n - 4
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'phwh', n = 38 WHERE ('x' || c < 'jneh') OR (n IS NULL)
DELETE FROM t1 WHERE name <> 'svu'
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 46, 'w'), (2, 2, 38, 'nwqm')
SELECT k FROM t3 WHERE k + 8 = 29
SELECT id, id / 2 FROM t1 WHERE (v + 4 < -5) OR (('p' || name < 'wxz') AND (v + 4 >= -25))
DELETE FROM t3 WHERE ('sx' || s <> 'njah') AND ((s <> s) OR (k IS NULL))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DROP TABLE IF EXISTS t3
SELECT k, k / 7 AS al1, k - 6 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (21, 'yxjcb'), (13, NULL)
UPDATE t1 SET name = 'ohoyl' WHERE id + 4 >= 11
SELECT * FROM t1 WHERE ((id * 2 <= -3) OR (v - 6 > -13)) AND (NOT (id IS NOT NULL))
DELETE FROM t2
SELECT b % 7, b + 1 AS al1 FROM t2
INSERT INTO t3 (k, s) VALUES (16, NULL), (17, 'gn'), (2, 'd')
COMMIT
BEGIN
SELECT * FROM t2 WHERE c = 'wubzi'
DELETE FROM t1 WHERE ('qx' <= 'o') AND (name IS NULL)
DELETE FROM t2 WHERE b - 9 > 41
UPDATE t2 SET c = c || 'wb', n = n - 1
DELETE FROM t3
UPDATE t1 SET v = v % 7 WHERE NOT (name <> name)
INSERT INTO t1 (id, v, name) VALUES (35, NULL, 'vit')
UPDATE t1 SET name = 'vrzmg', v = v - 2 WHERE (NOT (id <> v)) OR (name IS NULL)
DELETE FROM t1
COMMIT
BEGIN
DELETE FROM t3 WHERE ((k >= k) OR (s < s)) OR (s = 'ewi')
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'bz'), (26, -8, 'o'), (14, -36, 'xpbjj')
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'vkkqh'), (31, -38, 'ldq')
DELETE FROM t1 WHERE id > -28
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -49, 'mdezx')
UPDATE t2 SET c = c || 'p'
DELETE FROM t2 WHERE NOT (n = a)
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 18, 'pv'), (4, 4, -29, 'bb')
INSERT INTO t3 (k, s) VALUES (11, 'str'), (28, 'lvq')
UPDATE t2 SET c = c || 'vswr', n = n - 8 WHERE c IS NOT NULL
SELECT b, b, c FROM t2
COMMIT
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3 WHERE 'xvj' || s <= 'xdqv'
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (13, -12, 'fxdn'), (4, 50, 'nuztl')
DELETE FROM t1 WHERE (name > name) OR (NOT (id * 2 >= 15))
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -48, 'ykx'), (3, 4, NULL, NULL), (4, 0, -33, 's')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
SELECT n, c, n % 7 FROM t2
COMMIT
SELECT * FROM t3
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT v AS al0 FROM t1 WHERE NOT ((v > id) OR (v <> -30))
INSERT INTO t3 (k, s) VALUES (0, 'kqh'), (20, 'vqz')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = 'pxja'
UPDATE t1 SET name = 'iyuc'
SELECT s, k, k FROM t3 WHERE k * 2 = 46
INSERT INTO t3 (k, s) VALUES (2, 'nxuc'), (1, 'bmtcd'), (28, 'v')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k % 2, k + 5 AS al1, k - 2 AS al2 FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE ((id IS NULL) OR (37 < 38)) OR (NOT (v <> -24))
COMMIT
BEGIN
DELETE FROM t3
UPDATE t3 SET s = 'vqi' WHERE (s > s) OR (k > k)
SELECT id, v AS al1 FROM t1 WHERE ((name = 'xst') AND (id < id)) OR (v IS NOT NULL)
SELECT name, v - 5, v FROM t1 WHERE id < -40
SELECT id AS al0 FROM t1 WHERE 'up' <> 'lgb'
UPDATE t3 SET s = s || 'og' WHERE NOT (NOT (k IS NULL))
DELETE FROM t1 WHERE NOT ((name < name) AND (v <> 7))
SELECT c FROM t2
UPDATE t1 SET name = 'atc', v = v + 3 WHERE v <= v
INSERT INTO t3 (k) VALUES (25), (26)
ROLLBACK
BEGIN
SELECT id, id, 2 AS al2 FROM t1 WHERE (name < name) OR ('dqjob' || name > 'qoqif')
SELECT a - 9 AS al0, c FROM t2
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (30, 46, NULL)
DELETE FROM t3 WHERE k + 4 >= 7
UPDATE t2 SET n = n % -3, c = c || 'dgxme' WHERE ((a = a) OR (n * 2 <= 28)) OR ((n <= a) AND (b <= a))
UPDATE t2 SET n = n - 7
INSERT INTO t3 (k, s) VALUES (5, NULL)
DELETE FROM t1
UPDATE t3 SET s = s || 'i'
DELETE FROM t3 WHERE s IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (26)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'abgch'), (12, 'zfpg')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 44, 'rwg'), (3, 5, -49, 'chch'), (0, 3, -5, 'gyiqb')
COMMIT
DELETE FROM t1
BEGIN
SELECT name FROM t1 WHERE (id > v) OR ((v + 7 <> 14) AND (name <= name))
DELETE FROM t1 WHERE v + 5 = -3
DELETE FROM t1 WHERE name > name
INSERT INTO t1 (id, v, name) VALUES (18, -12, 'vtll'), (31, -48, NULL), (33, 18, 'stud')
SELECT id, v AS al1, v FROM t1
INSERT INTO t3 (k) VALUES (12), (11), (24)
INSERT INTO t1 (id, v, name) VALUES (26, -30, 'vhso'), (13, 24, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t2 WHERE n > -48
INSERT INTO t3 (k) VALUES (7)
ROLLBACK
SELECT v / 7 AS al0 FROM t1 WHERE (NOT (id >= 4)) OR (v IS NULL)
SELECT v FROM t1 WHERE NOT (v <= 8)
UPDATE t2 SET n = n - 7, c = c || 'f' WHERE NOT (b > -45)
DROP TABLE IF EXISTS t1
DROP TABLE IF EXISTS t3
BEGIN
SELECT * FROM t3 WHERE NOT ((k = k) AND (s IS NULL))
DROP TABLE IF EXISTS t3
SELECT * FROM t1 WHERE ((id - 4 = 18) AND (name || 'uzg' <> 'rsfe')) AND ((v <= 16) AND (name >= name))
SELECT n, n + 1 AS al1, b FROM t2 WHERE b IS NOT NULL
INSERT INTO t3 (k) VALUES (4)
UPDATE t1 SET v = -21, name = 'h' WHERE (NOT (id <= -45)) OR (id > id)
COMMIT
BEGIN
SELECT * FROM t3 WHERE k > k
SELECT id, name FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (23), (7)
COMMIT
BEGIN
SELECT * FROM t2 WHERE ((c > c) AND (c IS NOT NULL)) OR ((n + 3 <= 48) AND (c IS NULL))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT s, k AS al1 FROM t3 WHERE s IS NOT NULL
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET n = n % 2, c = c || 'vx' WHERE NOT ((c IS NULL) OR (b < 8))
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -24, NULL), (2, 6, NULL, 'em'), (2, 2, NULL, 'i')
INSERT INTO t3 (k, s) VALUES (20, 'xv')
INSERT INTO t3 (k, s) VALUES (1, 'node'), (4, 'ttq')
COMMIT
BEGIN
SELECT k % 2 FROM t3 WHERE (s > 'tb') OR (k >= -19)
SELECT k FROM t3 WHERE NOT ('aonhn' || s = 'gjfia')
UPDATE t2 SET c = 'qq' WHERE (NOT ('wpoc' = 'myu')) OR (NOT (b >= 7))
UPDATE t3 SET s = s || 'dglz' WHERE ((k * 3 <= 31) OR (k * 2 = 15)) AND (k <= k)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -9, 'en'), (5, 2, NULL, 'ultc')
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT c, c, a FROM t2 WHERE n = -3
UPDATE t3 SET s = 'hx' WHERE k < k
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 3, 'uwih')
SELECT name, id, id AS al2 FROM t1 WHERE NOT (NOT (name >= name))
SELECT name FROM t1 WHERE 'to' = 'cgei'
UPDATE t2 SET c = c || 'nrjz', n = n - 9 WHERE a IS NOT NULL
DELETE FROM t3 WHERE k + 4 > 27
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -32, 'qw'), (1, 2, NULL, 'dii')
DELETE FROM t3 WHERE k >= k
COMMIT
BEGIN
SELECT name, id - 6, name FROM t1 WHERE v + 7 <= -22
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, NULL, 'udf'), (5, 2, 12, 'jrza'), (0, 4, -35, 'tgv')
SELECT a, b / 7 FROM t2 WHERE (b >= 41) AND (c <= 'ulop')
UPDATE t3 SET s = 'omyjv' WHERE k IS NULL
UPDATE t1 SET name = 'pacio', v = v % 7 WHERE -23 > -33
SELECT id FROM t1 WHERE (NOT (id + 6 < -24)) AND ((id > 44) AND (v <> v))
SELECT a AS al0 FROM t2 WHERE a = 42
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, NULL, 'djjdz')
SELECT b, n - 7, a FROM t2 WHERE b < b
INSERT INTO t3 (k, s) VALUES (28, 'osq')
COMMIT
BEGIN
UPDATE t3 SET s = 'aqjm' WHERE k <> 43
SELECT b AS al0, b, a - 5 AS al2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (36, -27, NULL)
SELECT n / 7 AS al0 FROM t2 WHERE NOT (c || 'fs' <= 'swk')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE NOT ((id <= v) OR (name IS NULL))
INSERT INTO t1 (id, v, name) VALUES (26, -31, NULL)
SELECT * FROM t2 WHERE NOT (a >= 2)
DELETE FROM t1 WHERE v < 30
INSERT INTO t3 (k) VALUES (12), (16)
SELECT * FROM t1 WHERE (name IS NOT NULL) OR ((id IS NOT NULL) AND (v <> v))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k FROM t3 WHERE k > -11
INSERT INTO t3 (k, s) VALUES (8, 'uhi')
INSERT INTO t3 (k, s) VALUES (27, 'xq')
SELECT * FROM t3
UPDATE t1 SET v = 29 WHERE v > v
UPDATE t2 SET n = n + 4
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'h'), (5, 1, -8, 'vx')
COMMIT
BEGIN
SELECT * FROM t1 WHERE (id IS NULL) AND ((name = name) OR (v % 2 = 50))
COMMIT
SELECT s, s, s FROM t3 WHERE NOT (s || 'mvu' <> 'o')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, 26, 'auin'), (23, 41, 'klrdy'), (38, NULL, 'kb')
SELECT n AS al0, c FROM t2 WHERE ((n >= 30) OR (a >= b)) AND (NOT (b <= b))
INSERT INTO t1 (id, v, name) VALUES (38, 5, 'w'), (-4, 37, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 26, 'iv')
DELETE FROM t1 WHERE v IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, 'b'), (6, 2, 36, 'dc'), (1, 5, 14, NULL)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (5, 'r'), (6, 'so')
DELETE FROM t3
DELETE FROM t2 WHERE ((c || 'j' < 'sxz') OR (a >= -19)) AND (b IS NOT NULL)
COMMIT
UPDATE t3 SET s = 'qahf' WHERE k >= k
BEGIN
SELECT * FROM t2 WHERE (c IS NULL) OR ((a > b) AND (c || 'w' < 'fsz'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 40, 'gavu'), (0, 4, 31, 'cnqx')
DELETE FROM t2
COMMIT
BEGIN
UPDATE t3 SET s = 'elhhu' WHERE k <> k
SELECT k AS al0, k, k FROM t3 WHERE (k % 7 > -45) AND ((k - 8 <> -37) AND (k > k))
SELECT name FROM t1 WHERE ((v IS NULL) OR (name < 'wj')) OR ((name >= name) OR (v < v))
SELECT k AS al0, s, -15 AS al2 FROM t3 WHERE (NOT (k IS NULL)) OR (k > k)
UPDATE t1 SET v = -33, name = name || 'iaer' WHERE id + 5 > 48
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k % 3 AS al0, k FROM t3 WHERE NOT (s = s)
SELECT id / 7 AS al0, id - 5 FROM t1 WHERE (id >= id) AND (v + 9 >= -42)
SELECT name, id % -3, v AS al2 FROM t1
INSERT INTO t1 (id, v, name) VALUES (31, 31, 'pcjgs'), (9, -39, 'i'), (5, 12, 'b')
ROLLBACK
BEGIN
UPDATE t2 SET c = 'jf', n = n - 6
INSERT INTO t3 (k, s) VALUES (20, NULL), (3, 'lihev'), (8, 'a')
INSERT INTO t1 (id, v, name) VALUES (-3, -20, 'zwqq'), (19, 27, 'y'), (35, NULL, 'ga')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -35, 'b'), (4, 6, 33, 'gniy'), (6, 5, 21, NULL)
INSERT INTO t1 (id, v, name) VALUES (30, 26, 'swk'), (5, -20, 'qkf')
DELETE FROM t2 WHERE c <= c
UPDATE t3 SET s = 'use'
SELECT * FROM t1 WHERE (NOT (name > name)) AND ((v = id) OR (name >= name))
UPDATE t1 SET name = 'ynslw', v = v + 2 WHERE id <> v
SELECT c FROM t2 WHERE a + 2 <> -49
DELETE FROM t3
COMMIT
DELETE FROM t2 WHERE a < 8
DELETE FROM t3 WHERE NOT ((s >= s) AND (s || 'noyy' >= 'bf'))
INSERT INTO t1 (id, v, name) VALUES (27, -34, 'h')
BEGIN
DELETE FROM t1 WHERE v >= 1
DELETE FROM t1 WHERE 'orfs' <= 'ikmrh'
SELECT v, v AS al1, name FROM t1 WHERE name IS NULL
INSERT INTO t1 (id, v, name) VALUES (14, 42, 'l'), (13, -4, 'afc'), (22, -17, 'yb')
INSERT INTO t3 (k) VALUES (29)
SELECT * FROM t2 WHERE (n >= a) OR (NOT (c <= c))
UPDATE t3 SET s = 'i' WHERE (k * 2 >= -15) OR (('wjd' > 'o') AND (s IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, NULL, 'nvmjn')
UPDATE t3 SET s = s || 'rtlo' WHERE NOT ('ljetr' || s <= 'nq')
UPDATE t2 SET c = c || 'vwmnb', n = 34 WHERE ((a <> 2) AND (c > 'lm')) AND ((b * 2 < -31) OR (b + 6 <> 6))
UPDATE t2 SET c = 'xkl' WHERE ((a + 7 = -21) AND (n = 30)) OR (NOT (n * 2 <= 48))
SELECT k FROM t3 WHERE (NOT (s = 'qbo')) OR ((k = k) OR (k - 7 <> -37))
COMMIT
DELETE FROM t2 WHERE (('cgjk' || c < 'cinp') OR (c IS NOT NULL)) AND ('cs' || c = 'osqqv')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (13, 14, 'cw'), (4, 44, 'oovb'), (-5, NULL, 'regw')
SELECT s, s, k % 2 FROM t3 WHERE (NOT (k * 2 < 32)) OR ((k <> k) AND (k < 5))
DELETE FROM t3 WHERE NOT (k <> -33)
UPDATE t1 SET name = name || 'q' WHERE ((v >= id) OR (v <> v)) AND (id + 8 < -30)
INSERT INTO t1 (id, v, name) VALUES (-5, -1, 'mdmv')
COMMIT
SELECT s, k AS al1, s FROM t3
BEGIN
SELECT id, name FROM t1
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (31, -8, 'mw')
DELETE FROM t2 WHERE c = c
UPDATE t3 SET s = 'jp'
UPDATE t3 SET s = s || 'fqsjt' WHERE (s > 'gby') AND (k <> k)
UPDATE t3 SET s = 'melpb' WHERE s || 'u' < 'jt'
INSERT INTO t3 (k, s) VALUES (24, NULL), (7, NULL), (15, 'si')
SELECT id FROM t1 WHERE NOT ('q' || name <= 'o')
INSERT INTO t3 (k, s) VALUES (25, 'tosz')
INSERT INTO t1 (id, v, name) VALUES (10, -33, NULL), (-1, 4, 'm')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t3 (k, s) VALUES (2, 'bjgh')
SELECT * FROM t1 WHERE NOT ('citk' || name >= 'jzcyk')
COMMIT
BEGIN
SELECT c FROM t2 WHERE b + 5 <= -45
UPDATE t1 SET name = name || 'fkhp' WHERE (NOT (id <= v)) OR (name = 'bb')
INSERT INTO t1 (id, v, name) VALUES (-2, -6, 'bogcn'), (21, -40, NULL), (15, 32, 'zn')
INSERT INTO t3 (k, s) VALUES (5, 'wrsno'), (28, 'qgdsh'), (16, 'fno')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t1 (id, v, name) VALUES (23, NULL, 'kan'), (7, -11, 'x'), (18, -31, 'uvt')
SELECT a / -3, a FROM t2
COMMIT
BEGIN
DELETE FROM t2 WHERE NOT ((n IS NULL) OR (b + 7 >= -33))
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (7, 10, 'pn'), (-3, -49, 'tzn')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3
DROP TABLE IF EXISTS t3
COMMIT
BEGIN
SELECT b + 9 AS al0, c, b FROM t2 WHERE ((n - 8 <= 1) OR (a - 9 < -19)) OR (b <> a)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'yfke' WHERE 'pde' || s > 'cb'
UPDATE t2 SET c = 'caj', n = n % 2 WHERE (c <> c) OR (NOT (c < 'tgp'))
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, NULL, 'ioaz'), (1, 4, 35, 'oqr')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 30, 'kbf')
SELECT * FROM t1
UPDATE t1 SET v = v - 9, name = name || 'uk' WHERE (NOT ('ktp' = 'xudie')) AND (name IS NOT NULL)
ROLLBACK
BEGIN
SELECT * FROM t3 WHERE s IS NOT NULL
COMMIT
UPDATE t3 SET s = s || 'w'
BEGIN
SELECT * FROM t1 WHERE NOT (name || 'ijzm' >= 'envme')
INSERT INTO t3 (k) VALUES (3)
UPDATE t1 SET v = v % -3, name = name || 'ckm'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 50, 'jkrvy'), (3, 1, 9, 'ht'), (0, 0, 22, 'i')
SELECT name, name FROM t1
SELECT c, n FROM t2 WHERE NOT (c || 'jt' <= 'u')
SELECT a, b FROM t2
SELECT k, k % -3, 34 AS al2 FROM t3
COMMIT
BEGIN
SELECT * FROM t1
SELECT * FROM t2 WHERE a = -3
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
UPDATE t2 SET n = 35 WHERE ((a = a) AND (c <= c)) OR (c || 'att' >= 'jbeg')
INSERT INTO t1 (id, v, name) VALUES (11, 8, 'dub'), (39, 38, 'nk')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (5)
DELETE FROM t1 WHERE id <> -30
SELECT * FROM t1
INSERT INTO t1 (id, v, name) VALUES (16, 39, 'r'), (12, -37, NULL)
INSERT INTO t1 (id, v, name) VALUES (13, 25, 'za')
SELECT * FROM t3 WHERE (NOT (29 >= -5)) OR (NOT (k * 3 < 14))
DELETE FROM t2 WHERE a >= 20
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (8, 23, NULL), (2, -28, 'qptaw')
UPDATE t3 SET s = s || 'vvek' WHERE (NOT ('y' <= 'ltdpj')) OR (NOT (k IS NOT NULL))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k % -3 FROM t3
UPDATE t1 SET name = name || 'kulu', v = -14
DELETE FROM t1 WHERE v = 41
UPDATE t1 SET name = 'rfph' WHERE NOT (name >= name)
UPDATE t3 SET s = 'sb' WHERE s || 'jl' >= 'vyef'
SELECT id + 2 AS al0 FROM t1 WHERE v + 3 >= 4
ROLLBACK
BEGIN
UPDATE t1 SET name = 'yjx'
UPDATE t3 SET s = 'mg' WHERE k IS NOT NULL
INSERT INTO t3 (k, s) VALUES (23, 'u'), (19, 'ytpg')
INSERT INTO t1 (id, v, name) VALUES (-1, NULL, 'fmbtw'), (17, -17, 'chz')
SELECT b, n FROM t2 WHERE n - 9 = 23
UPDATE t3 SET s = 'mhpj' WHERE NOT (NOT (k + 2 >= 26))
INSERT INTO t3 (k) VALUES (29)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -3, 'eseqy')
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, 'togsh'), (0, 0, 17, 'cw'), (4, 0, -18, 'tvi')
UPDATE t1 SET name = 'hk' WHERE NOT (id - 2 >= 28)
INSERT INTO t3 (k) VALUES (11)
SELECT id % 3 AS al0, id, id / 2 AS al2 FROM t1 WHERE (('z' = 'k') AND (name IS NULL)) AND ((name IS NOT NULL) OR (v + 6 < -3))
DELETE FROM t2 WHERE b <= -34
SELECT k, k / 3 AS al1 FROM t3 WHERE k < k
UPDATE t3 SET s = 'mry' WHERE NOT (s IS NULL)
INSERT INTO t1 (id, v, name) VALUES (36, -34, 'wav'), (38, 35, 'owgd'), (12, 28, 'vb')
SELECT k, k, s FROM t3
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (37, 16, 'crj'), (1, -2, 'gd')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT s FROM t3 WHERE 'ygnm' <> 'wc'
SELECT k, s FROM t3 WHERE ((k % 3 = 2) AND (k < k)) AND (k IS NOT NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k) VALUES (5), (0)
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 3, NULL)
INSERT INTO t3 (k, s) VALUES (9, 'kes')
SELECT * FROM t2 WHERE c IS NOT NULL
DELETE FROM t3 WHERE NOT ((k <> k) AND (s <> s))
SELECT k - 1, s FROM t3 WHERE ((s IS NOT NULL) OR (k + 5 < 30)) OR (NOT (k + 8 < 42))
INSERT INTO t1 (id, v, name) VALUES (4, -36, 'clg'), (27, -13, 'uc')
INSERT INTO t3 (k, s) VALUES (1, 'rqift')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, NULL, 'fjwdc'), (2, 3, 1, 'v'), (5, 0, 7, 'ia')
DROP TABLE IF EXISTS t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE ((c = c) OR (b <> b)) OR (NOT (c || 'e' <= 'cmh'))
UPDATE t2 SET n = n - 9 WHERE (NOT (-25 <> 49)) AND (c IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (11, 48, 'yjot'), (40, 50, 'neeqx')
SELECT * FROM t3 WHERE k <> k
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = s || 'mnur'
UPDATE t1 SET v = 8 WHERE id IS NULL
COMMIT
BEGIN
SELECT c, a % 3 AS al1, c FROM t2 WHERE (n > a) OR (('bqzn' = 'fele') OR (a + 3 >= -22))
UPDATE t1 SET v = 44
INSERT INTO t3 (k, s) VALUES (23, 'zzc'), (20, 'wwjkp'), (0, 'zukrv')
SELECT id / 7, name FROM t1
SELECT -41 FROM t1 WHERE ((name >= name) OR (v >= -14)) OR (name <> 'gxfzz')
UPDATE t2 SET n = n + 8
INSERT INTO t1 (id, v, name) VALUES (39, 25, 'nrbmx')
INSERT INTO t3 (k, s) VALUES (8, 'lumg'), (20, 'b'), (20, 'dknqm')
DELETE FROM t3 WHERE NOT (k * 2 = -49)
INSERT INTO t3 (k) VALUES (5), (15), (5)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (26, 'f'), (27, 't'), (11, 'r')
DELETE FROM t3 WHERE k = -49
UPDATE t2 SET c = 'fqyqb' WHERE NOT ((b <= -37) OR (c IS NULL))
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 11, NULL), (0, 2, 7, 'jgotr')
INSERT INTO t3 (k, s) VALUES (12, 'k'), (9, 'sezti')
INSERT INTO t3 (k, s) VALUES (6, 'd')
ROLLBACK
BEGIN
UPDATE t2 SET n = -42, c = 'eet'
UPDATE t3 SET s = 'x'
SELECT k, k FROM t3
UPDATE t1 SET name = 'dn', v = v - 3 WHERE (v > -23) OR ((name < name) OR (v <> v))
UPDATE t2 SET c = 'ebb' WHERE c || 'ws' > 'fg'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
SELECT k + 5 AS al0, k % 2 AS al1 FROM t3
SELECT k - 7 AS al0, k % -3 AS al1, k FROM t3 WHERE s || 'cdi' <> 'i'
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 30, 'cojv')
UPDATE t3 SET s = s || 'sjp' WHERE s <= s
SELECT id / 2 FROM t1 WHERE 'wmbf' <= 'b'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (3, 'n'), (10, 'yil'), (11, 't')
UPDATE t1 SET v = -21 WHERE NOT (v IS NOT NULL)
SELECT * FROM t2
COMMIT
UPDATE t1 SET v = v % 2 WHERE v > v
BEGIN
DELETE FROM t1 WHERE id = -44
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 35, 'i'), (5, 2, 5, 'btwag')
UPDATE t3 SET s = s || 'ca' WHERE k <= k
SELECT k / -3 FROM t3 WHERE k + 1 < 31
COMMIT
BEGIN
DELETE FROM t1
UPDATE t1 SET name = name || 'g', v = v % 3 WHERE v > 44
INSERT INTO t3 (k, s) VALUES (6, NULL)
SELECT -32 AS al0, k, k FROM t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
BEGIN
UPDATE t2 SET c = c || 'qimih', n = n - 3 WHERE a IS NOT NULL
DELETE FROM t3 WHERE k % 2 > -40
INSERT INTO t1 (id, v, name) VALUES (14, NULL, NULL), (29, -9, 'wqgyt')
UPDATE t1 SET v = v + 2 WHERE id IS NOT NULL
DELETE FROM t2 WHERE b > n
DELETE FROM t3
UPDATE t1 SET name = name || 'bnjr' WHERE (name <= 'zxmh') AND (name >= 'lnkc')
INSERT INTO t3 (k, s) VALUES (15, NULL)
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 13, 'db'), (4, 3, 33, NULL)
UPDATE t1 SET name = 'duhk' WHERE id <> v
UPDATE t2 SET n = n - 8, c = c || 'r' WHERE c = 'ytykq'
DELETE FROM t2 WHERE ('rkyzs' || c < 'fwzt') OR (n IS NOT NULL)
UPDATE t3 SET s = 'wo' WHERE NOT (NOT (k * 2 > -1))
SELECT v AS al0, v FROM t1
UPDATE t2 SET n = n + 2 WHERE a = n
INSERT INTO t3 (k, s) VALUES (1, 'zfdwb'), (11, 'lc')
INSERT INTO t1 (id, v, name) VALUES (-2, -2, 'hinrf'), (39, 50, 'otjz'), (8, -32, 'og')
SELECT -27 FROM t1
INSERT INTO t3 (k, s) VALUES (14, 'ejc'), (30, 'iaskk')
COMMIT
UPDATE t3 SET s = 'd' WHERE (NOT (s || 'hpyqp' <= 'co')) OR (('d' = 'a') OR (s >= 'pal'))
BEGIN
UPDATE t2 SET c = c || 't'
SELECT n FROM t2 WHERE ('hs' || c <= 'uaa') OR (b <> 38)
UPDATE t2 SET n = -13 WHERE b + 3 <= -41
UPDATE t1 SET name = 'vvecv', v = v + 3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-2, 50, 'uhdbp')
INSERT INTO t1 (id, v, name) VALUES (-3, 47, NULL), (25, -32, 'j')
UPDATE t3 SET s = 'm' WHERE (('ibnm' >= 'd') AND (k >= k)) OR (NOT (s <= s))
SELECT * FROM t2 WHERE (NOT ('t' = 'fbrdb')) AND (n <= b)
DROP TABLE IF EXISTS t2
UPDATE t2 SET c = 'i'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE s < s
COMMIT
BEGIN
UPDATE t2 SET n = n % -3, c = c || 'bjq' WHERE 'gsohb' || c <= 'bhvcf'
UPDATE t1 SET v = v % 7 WHERE NOT ((v = 33) AND (name = 'kvr'))
SELECT * FROM t2 WHERE 'cimgm' >= 'hjask'
SELECT k, s, s FROM t3 WHERE 26 <= -28
DELETE FROM t1 WHERE name IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, NULL, 'evo'), (1, 0, 47, 'x'), (6, 1, -1, 'v')
SELECT name FROM t1
COMMIT
INSERT INTO t1 (id, v, name) VALUES (30, -1, 'nyyb')
SELECT * FROM t3 WHERE 'xtdv' || s = 'ftlu'
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -34, 'hkx')
UPDATE t1 SET v = v + 5, name = name || 'd' WHERE ((id IS NULL) OR (id * 3 <= 44)) OR (name >= name)
INSERT INTO t1 (id, v, name) VALUES (16, 43, 'koq'), (3, NULL, 'y')
INSERT INTO t1 (id, v, name) VALUES (9, 17, 'n'), (12, 16, 'je')
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -45, 'jr')
SELECT * FROM t2
UPDATE t3 SET s = 'fb' WHERE s <= s
DELETE FROM t1 WHERE ((name || 'krk' >= 'zkpv') AND (id IS NULL)) OR (NOT (v - 7 <= -40))
UPDATE t2 SET n = n % 3, c = c || 'nj' WHERE 'dtd' || c <> 'm'
INSERT INTO t3 (k, s) VALUES (27, 'uiqkn')
UPDATE t3 SET s = 'f'
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
DELETE FROM t1
UPDATE t1 SET name = name || 'acsq' WHERE (NOT ('h' || name <> 'ai')) OR (NOT (v >= id))
BEGIN
SELECT v, id - 3, v + 7 AS al2 FROM t1 WHERE name = name
INSERT INTO t3 (k, s) VALUES (0, 'r'), (6, 'yjq'), (27, 'r')
INSERT INTO t1 (id, v, name) VALUES (-3, NULL, 'ykrv')
INSERT INTO t3 (k) VALUES (5), (3)
SELECT k + 3 AS al0, k % -3 FROM t3 WHERE 3 <= 14
DELETE FROM t2 WHERE (NOT (n <= -42)) AND (n + 5 < 9)
UPDATE t1 SET name = name || 'her', v = v % 7
DELETE FROM t2 WHERE b >= b
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'anft', v = v - 1 WHERE NOT (name <> name)
INSERT INTO t1 (id, v, name) VALUES (21, 14, NULL), (-5, 46, NULL), (8, NULL, NULL)
INSERT INTO t1 (id, v, name) VALUES (16, NULL, NULL), (2, -15, 'lmo'), (22, NULL, 'bjeb')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k / 2 AS al0, k FROM t3 WHERE ((s > s) OR (s <= s)) AND (k <= k)
SELECT v + 5, v / 7 AS al1 FROM t1 WHERE 7 = -8
DELETE FROM t2
COMMIT
BEGIN
SELECT s FROM t3 WHERE k < k
SELECT c, b AS al1 FROM t2 WHERE n <= 30
SELECT s FROM t3 WHERE s >= s
INSERT INTO t3 (k) VALUES (6), (3)
SELECT * FROM t1 WHERE (('swp' <= 'kmg') AND (v IS NOT NULL)) AND (name <> name)
UPDATE t3 SET s = 'eynsh' WHERE (k < -44) AND ('fkf' || s = 'jd')
UPDATE t1 SET name = 'yhxkc' WHERE -38 > 0
UPDATE t3 SET s = s || 'jg' WHERE (k IS NULL) OR (k > k)
SELECT * FROM t2 WHERE ((a <= 50) OR (b IS NOT NULL)) OR ('sa' >= 'n')
SELECT n FROM t2 WHERE NOT (b + 8 <= -11)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 9, 'x')
DROP TABLE t1
DROP TABLE t2
SELECT s, k - 9, k FROM t3
SELECT v, id AS al1 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v, name, name FROM t1
INSERT INTO t3 (k, s) VALUES (3, 'pmarx')
DELETE FROM t2
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (31, 22, NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2
COMMIT
UPDATE t1 SET name = name || 'vd'
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -16, 's')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = -47, name = 'kneof' WHERE 'jh' >= 'ffo'
SELECT v, name FROM t1 WHERE id IS NOT NULL
UPDATE t1 SET name = 'n' WHERE name <= name
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, 45, 'ff'), (30, -26, 'qk'), (35, NULL, 'ruyi')
SELECT * FROM t3 WHERE k <= -48
INSERT INTO t1 (id, v, name) VALUES (18, -41, 'csmaf'), (0, 23, 'zbxn'), (25, 46, 'rhgky')
SELECT * FROM t1 WHERE v < 34
UPDATE t1 SET name = 'uaroz', v = v - 3 WHERE ((name || 'zyfhv' >= 'z') AND (name <= name)) OR (id = 41)
SELECT * FROM t3 WHERE NOT ((k = -5) AND (-40 <= -7))
INSERT INTO t1 (id, v, name) VALUES (32, -25, 'xmd'), (27, NULL, NULL)
UPDATE t2 SET c = c || 'vqpjt'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 48, NULL), (4, 6, NULL, 'ixn')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id, -21 FROM t1 WHERE (NOT (v = v)) AND (id * 2 < -18)
SELECT * FROM t2 WHERE b = -24
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE k % 2 < 32
SELECT k - 7 FROM t3
UPDATE t3 SET s = 'zikdb'
INSERT INTO t3 (k, s) VALUES (7, 'dyvud'), (30, 'yk')
DELETE FROM t3 WHERE s >= s
DELETE FROM t3 WHERE NOT (NOT (k > 23))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -44, NULL)
SELECT v / -3 AS al0 FROM t1 WHERE name < name
SELECT * FROM t2 WHERE b * 2 <= 21
INSERT INTO t3 (k, s) VALUES (12, 'q'), (29, 'l')
UPDATE t2 SET c = c || 'wrig', n = -15 WHERE c >= c
COMMIT
SELECT * FROM t3 WHERE ((k + 3 <> 20) OR (k <> -30)) OR (s <= s)
SELECT n, b, c FROM t2 WHERE ((b % 7 > 39) OR (c > c)) AND (b + 1 <> -6)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -40, 'op')
INSERT INTO t1 (id, v, name) VALUES (40, 40, NULL), (20, 36, 'h')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3 WHERE s IS NOT NULL
SELECT k, k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -16, 'bjevb'), (5, 5, -11, 'ak'), (2, 4, NULL, 'kdeum')
SELECT s, s FROM t3 WHERE NOT ((s >= s) AND (s < s))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id - 9 AS al0 FROM t1 WHERE NOT ((id IS NULL) AND (v > -17))
UPDATE t1 SET v = v + 8, name = 'jvp' WHERE ((id <= 47) AND (v * 2 <> -42)) OR ((id > id) AND (name >= name))
DELETE FROM t2 WHERE ((c = c) AND (n = -33)) OR ((c IS NOT NULL) OR (n > 44))
COMMIT
BEGIN
SELECT k AS al0, s FROM t3 WHERE k < 1
COMMIT
BEGIN
SELECT a - 8 AS al0 FROM t2 WHERE (('equ' || c < 'js') OR (n <> -31)) OR ((c >= c) AND (a <> 11))
UPDATE t2 SET c = 'qjzv', n = 36 WHERE n % 7 > 10
UPDATE t3 SET s = s || 'jhqtq' WHERE k - 8 >= 38
SELECT a - 8 AS al0, a FROM t2 WHERE ('unit' || c > 'elalo') OR (a = b)
DELETE FROM t2 WHERE c > c
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (29), (18)
SELECT k, s FROM t3 WHERE k <= -4
INSERT INTO t3 (k) VALUES (13), (10)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t1
INSERT INTO t1 (id, v, name) VALUES (1, -48, 'ax'), (-5, 24, 'zadty'), (22, 37, 'mlue')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'kocs'), (1, 6, 44, 'ee'), (3, 4, 11, 'z')
INSERT INTO t1 (id, v, name) VALUES (37, -21, 'xy'), (11, -48, 'nscm'), (24, 49, 'jc')
SELECT n, n, n FROM t2 WHERE n * 2 >= 50
COMMIT
BEGIN
DELETE FROM t2 WHERE NOT (c IS NULL)
DELETE FROM t2
DELETE FROM t3 WHERE NOT (NOT (s || 'f' < 'odsxl'))
SELECT id % 3 FROM t1 WHERE (id - 3 = 36) OR ((v - 9 <= 3) OR (v % -3 <> 11))
SELECT b AS al0, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (6, 37, 'cz')
INSERT INTO t1 (id, v, name) VALUES (25, -19, 'n'), (20, -38, 'ni'), (12, -5, 'ae')
UPDATE t3 SET s = s || 'hdks' WHERE k > k
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'br'), (28, NULL, 'kp'), (29, NULL, NULL)
UPDATE t2 SET c = 'tf', n = n + 6 WHERE NOT ((a < n) AND (c < c))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'dursm', v = -22 WHERE ((id + 7 = 14) AND (id < 10)) OR (NOT (id >= -45))
INSERT INTO t1 (id, v, name) VALUES (17, 3, 'wo')
DELETE FROM t2 WHERE n = b
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = v - 6, name = name || 'bto'
DELETE FROM t2 WHERE (n + 4 = -47) OR (NOT ('fcr' = 'zx'))
DELETE FROM t2 WHERE n + 9 >= -6
INSERT INTO t3 (k, s) VALUES (18, 'y')
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'kek', n = n + 3 WHERE n IS NOT NULL
INSERT INTO t3 (k, s) VALUES (14, 'cg')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT 25 AS al0, b - 1 AS al1, c FROM t2
SELECT * FROM t1 WHERE ((v + 7 < -32) AND (name <= name)) AND ((v < 48) AND (name || 'bzmju' <= 'jcgv'))
UPDATE t1 SET name = 'pbgjr', v = v + 4 WHERE name > name
UPDATE t3 SET s = s || 't' WHERE k >= -47
SELECT c, n AS al1, n FROM t2 WHERE ((n < a) AND (a <= -13)) OR (c IS NOT NULL)
UPDATE t2 SET n = 3 WHERE ((c <> c) OR (c IS NOT NULL)) OR ((b > -8) OR (a IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT c FROM t2
SELECT name, v, v FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 11, 'k'), (0, 1, -27, 'ziol'), (4, 2, 48, NULL)
UPDATE t3 SET s = 'om' WHERE k > k
INSERT INTO t1 (id, v, name) VALUES (14, 17, 'ufqy')
INSERT INTO t1 (id, v, name) VALUES (2, 45, 'h'), (20, 12, 'ttzdv')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t1
SELECT k FROM t3 WHERE s IS NOT NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k) VALUES (5), (12), (16)
SELECT id FROM t1
SELECT v, id, id + 2 AS al2 FROM t1 WHERE NOT (v < v)
UPDATE t3 SET s = 'ort' WHERE 'n' > 'kh'
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -33, 'z')
COMMIT
BEGIN
SELECT k / 2 AS al0, k FROM t3 WHERE (NOT (k + 9 <= 49)) OR (NOT (k <> k))
INSERT INTO t3 (k, s) VALUES (20, NULL), (5, 'hmf')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'xkkr')
SELECT * FROM t3 WHERE (s || 'ue' <> 'aadlf') AND (s >= s)
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 40, 'y'), (4, 1, 25, 'fwgm')
UPDATE t3 SET s = 'gws' WHERE s = s
SELECT -33 AS al0, id FROM t1 WHERE id % 7 <> 17
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, NULL, 'hb')
COMMIT
BEGIN
UPDATE t2 SET c = c || 'p' WHERE 27 = -45
UPDATE t2 SET n = n - 2, c = c || 'lzapr'
UPDATE t1 SET name = name || 'rmzyy', v = v + 3
SELECT * FROM t3 WHERE (NOT (s < s)) OR ((-23 > 36) OR (s IS NULL))
UPDATE t1 SET name = NULL, v = v + 7 WHERE name IS NULL
COMMIT
UPDATE t3 SET s = s || 'rfmk' WHERE NOT ((k < k) AND (s IS NOT NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, NULL, 'wjc')
INSERT INTO t1 (id, v, name) VALUES (9, 47, 'cx'), (-5, 25, 'rahp'), (-5, NULL, NULL)
UPDATE t3 SET s = s || 'zrw' WHERE NOT ((k > 15) OR (k IS NOT NULL))
UPDATE t1 SET v = -49, name = 'jlgrt' WHERE name = name
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (13, 'nw'), (23, 'cyr'), (4, 'vnk')
UPDATE t1 SET name = name || 'gub', v = v + 9 WHERE 18 > 48
INSERT INTO t1 (id, v, name) VALUES (29, NULL, 'ahiw'), (13, -47, NULL), (-1, -35, 'hh')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (39, 36, 'n'), (17, -49, 'jax')
UPDATE t3 SET s = s || 'sm' WHERE k > k
DELETE FROM t3 WHERE (k >= k) OR (NOT (k IS NULL))
SELECT v AS al0 FROM t1 WHERE NOT ((id > 10) OR (name <> name))
UPDATE t3 SET s = s || 'd' WHERE NOT (NOT (s >= 'lf'))
SELECT k FROM t3
COMMIT
DELETE FROM t2
BEGIN
SELECT * FROM t3
SELECT k, k, k - 6 FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT a FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -37, 'qdrma')
INSERT INTO t3 (k) VALUES (23)
UPDATE t2 SET n = -6, c = c || 'gykdq'
UPDATE t1 SET v = 38 WHERE name > name
UPDATE t2 SET c = c || 'hi' WHERE (NOT (b - 9 <> -38)) AND (c < 'de')
UPDATE t2 SET n = 35, c = 'e' WHERE ((n IS NULL) AND (c < c)) AND ((a IS NOT NULL) AND ('gtp' || c = 'qvut'))
COMMIT
UPDATE t3 SET s = s || 'w'
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DROP TABLE IF EXISTS t3
COMMIT
BEGIN
DELETE FROM t3
UPDATE t3 SET s = 'gs' WHERE (s > s) OR (NOT (s < s))
COMMIT
BEGIN
SELECT name, id AS al1 FROM t1 WHERE id > id
SELECT id AS al0 FROM t1
DELETE FROM t2 WHERE c > c
INSERT INTO t3 (k, s) VALUES (28, NULL)
UPDATE t1 SET name = name || 'x', v = 18
SELECT id FROM t1 WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (19, NULL, 'jypen'), (1, NULL, 'mhkie')
SELECT n FROM t2 WHERE c >= 'qiqvs'
INSERT INTO t3 (k, s) VALUES (25, 'sgxo')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'sh', n = 8
INSERT INTO t3 (k) VALUES (22)
INSERT INTO t3 (k) VALUES (12), (30)
DROP TABLE t3
INSERT INTO t3 (k, s) VALUES (1, 'rx')
INSERT INTO t1 (id, v, name) VALUES (-2, 29, 'gi'), (0, -49, 'ud')
INSERT INTO t3 (k, s) VALUES (19, 'xlap'), (26, 'ov')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET name = name || 'vfy'
INSERT INTO t1 (id, v, name) VALUES (6, -3, 'f'), (13, NULL, 'z')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'k' WHERE k * 3 <> 43
DROP TABLE IF EXISTS t1
SELECT * FROM t3
DELETE FROM t3 WHERE (('p' || s <> 'wjh') OR (k IS NOT NULL)) AND ((k * 2 > -5) OR (k <= -8))
SELECT v - 7 AS al0 FROM t1 WHERE NOT (v IS NULL)
COMMIT
SELECT c FROM t2 WHERE c <> c
BEGIN
SELECT * FROM t1 WHERE NOT (NOT (v - 2 < -34))
DELETE FROM t2
INSERT INTO t3 (k) VALUES (15), (1)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 8, NULL)
SELECT id AS al0, v FROM t1 WHERE id IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -14, 'yx')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT k + 2 AS al0, k / 3 AS al1, k + 3 AS al2 FROM t3 WHERE (s <> 'mw') OR (k <= k)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -40, NULL), (0, 4, NULL, 'ok'), (5, 0, -42, 'proj')
UPDATE t3 SET s = s || 'wt'
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, NULL, 'nkpu'), (2, 0, 16, 'ljp'), (4, 1, -24, 'ym')
INSERT INTO t3 (k) VALUES (23)
INSERT INTO t1 (id, v, name) VALUES (23, -5, 'lwopw'), (40, 32, 'jye')
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (-4, -1, NULL)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, -41, NULL), (7, NULL, 'bnp')
SELECT v + 9 AS al0, v FROM t1
SELECT n / 7 FROM t2 WHERE c <= c
SELECT * FROM t2
DELETE FROM t3 WHERE k <= -29
SELECT b AS al0, n + 7, c FROM t2
DELETE FROM t3 WHERE s || 'gg' <> 'kxxkq'
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 9, 'zdp'), (1, 3, -27, 'qotfh')
DELETE FROM t1
SELECT c, a FROM t2
INSERT INTO t1 (id, v, name) VALUES (17, -38, NULL), (4, 14, 'iiz'), (14, NULL, 'jdms')
DELETE FROM t2
COMMIT
DELETE FROM t1
BEGIN
DELETE FROM t1 WHERE ((id >= id) AND (v % 7 > -16)) AND ((v + 1 <= -39) AND (-50 > -34))
UPDATE t1 SET name = 'fsgz', v = v % -3 WHERE id * 2 = -33
UPDATE t3 SET s = 'w' WHERE s IS NOT NULL
SELECT * FROM t2 WHERE n <= b
DELETE FROM t3 WHERE (k + 5 <> 3) OR ((s || 'ej' >= 'dbrj') OR (k - 7 <> -46))
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = 'coua'
INSERT INTO t3 (k, s) VALUES (10, NULL), (29, NULL)
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 31, NULL), (2, 4, 40, 'c'), (0, 1, -6, 'kkf')
INSERT INTO t3 (k, s) VALUES (25, 'dfjc')
COMMIT
BEGIN
SELECT * FROM t3 WHERE s <> s
SELECT * FROM t2 WHERE ((c < c) AND (b < a)) OR (NOT (c <> c))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT s FROM t3 WHERE s IS NOT NULL
SELECT k, k, k AS al2 FROM t3 WHERE NOT (k - 2 >= -50)
INSERT INTO t3 (k, s) VALUES (0, 'id'), (23, 'cf'), (24, NULL)
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'gidd' WHERE NOT ((k + 5 > -37) OR (k + 7 <> -20))
UPDATE t2 SET n = n % 7, c = 'htl' WHERE (-44 <= -12) AND ((n - 5 = 22) AND (n > b))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT 36, s, k AS al2 FROM t3 WHERE (s || 'vb' > 'szhak') AND ((k = k) OR (k - 8 <> 36))
INSERT INTO t3 (k, s) VALUES (14, 'xqswb'), (15, 'ew')
DELETE FROM t2
SELECT a - 5 AS al0, a FROM t2
SELECT id / 7 AS al0 FROM t1
COMMIT
SELECT k FROM t3 WHERE k <> -9
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'kzwpk', n = -29
UPDATE t3 SET s = 'qkfam' WHERE ((k < 29) OR (s > 'cgdm')) OR (-50 = 34)
SELECT * FROM t3 WHERE s < s
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -35, 'q'), (1, 2, 22, 'ed'), (0, 2, NULL, 'neol')
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, NULL, 'dota'), (2, 0, NULL, 'bx'), (4, 2, 6, 'wd')
UPDATE t2 SET n = n + 1, c = 'kzj' WHERE ('b' || c <= 'glvk') AND ((c < c) AND (c = c))
DELETE FROM t3 WHERE NOT ((s IS NOT NULL) AND (k > 4))
UPDATE t3 SET s = s || 'ymy'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE k < -38
DELETE FROM t1
INSERT INTO t3 (k) VALUES (15), (29), (2)
INSERT INTO t3 (k, s) VALUES (13, 'm'), (3, 'xt')
INSERT INTO t1 (id, v, name) VALUES (37, -31, 'iflnf'), (30, NULL, 'p'), (11, NULL, 'ymhr')
INSERT INTO t3 (k, s) VALUES (6, 'ws'), (16, 'omnk')
INSERT INTO t3 (k) VALUES (20), (28)
DROP TABLE IF EXISTS t3
SELECT * FROM t2 WHERE (NOT (c IS NOT NULL)) AND (c <> 'saz')
COMMIT
BEGIN
DELETE FROM t1
SELECT k, k AS al1 FROM t3 WHERE k + 2 >= -26
SELECT * FROM t2 WHERE c = 'mb'
INSERT INTO t3 (k, s) VALUES (13, NULL), (20, 'pj'), (16, 'kfu')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (19, 'lb'), (20, 'nlwp')
UPDATE t1 SET name = 'efz', v = v % 3 WHERE v IS NOT NULL
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t3 WHERE (k > k) AND (k * 2 <> -32)
UPDATE t2 SET n = n % -3, c = 'j' WHERE a - 5 > 46
DELETE FROM t2
SELECT a + 5, a FROM t2
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, -8, 'n'), (38, NULL, 'vtdd'), (8, 35, 'bkdj')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k) VALUES (28), (19), (16)
SELECT n % 2, c FROM t2
DELETE FROM t1
SELECT * FROM t1 WHERE NOT (v <> 32)
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (8, -4, 'j'), (-4, -28, NULL), (38, -48, 'wcdc')
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (9, 'lk'), (18, 'pvyv'), (5, 'ygaue')
SELECT * FROM t2 WHERE a IS NOT NULL
DELETE FROM t2 WHERE c || 'j' > 'a'
UPDATE t1 SET name = name || 'bysao', v = v + 8
COMMIT
BEGIN
SELECT * FROM t1 WHERE v <> -48
UPDATE t2 SET c = c || 'ycq', n = n - 3 WHERE b <> b
SELECT c, b + 7 FROM t2 WHERE n < b
SELECT a / 3, b / 7, c FROM t2 WHERE -7 = -33
SELECT * FROM t1 WHERE name IS NULL
COMMIT
UPDATE t2 SET n = n % 3, c = 'dzkdq'
BEGIN
DELETE FROM t3 WHERE k < k
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT 35 FROM t3 WHERE ('uduhj' < 't') AND ((k >= k) OR (k + 2 < -1))
DELETE FROM t2 WHERE (n = a) AND (NOT (c < c))
INSERT INTO t3 (k, s) VALUES (0, 'i'), (5, 'bji')
INSERT INTO t3 (k, s) VALUES (13, NULL)
UPDATE t1 SET v = v % 2 WHERE v < 2
UPDATE t1 SET v = v + 2, name = name || 'dolfh' WHERE name <= 'aipv'
DELETE FROM t3 WHERE (s <> s) AND (NOT (s IS NULL))
SELECT n + 7 AS al0, c, b AS al2 FROM t2 WHERE b - 5 = 36
ROLLBACK
BEGIN
DELETE FROM t3 WHERE s <> s
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -17, 'nyq')
SELECT v, v FROM t1 WHERE name < name
UPDATE t1 SET v = 38, name = 'ikddv' WHERE name >= name
SELECT id / 7 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 49, NULL)
UPDATE t3 SET s = s || 'iymbk' WHERE ((k IS NOT NULL) AND (k <= -4)) OR (k - 5 <> -8)
DELETE FROM t1 WHERE NOT (NOT (v IS NULL))
SELECT k FROM t3
SELECT 39, k + 8 FROM t3
UPDATE t1 SET v = v + 1 WHERE (name IS NULL) OR (NOT (id + 7 < 43))
SELECT a, c, a % 3 AS al2 FROM t2 WHERE NOT ((b * 3 < -48) AND (b <= n))
SELECT b + 7 AS al0, c FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t2
UPDATE t2 SET c = c || 'wzue'
COMMIT
BEGIN
SELECT * FROM t3 WHERE (NOT (s >= s)) AND (NOT ('tiu' || s >= 'ce'))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT v AS al0, id % 3 AS al1, name FROM t1 WHERE id <= v
ROLLBACK
SELECT * FROM t2 WHERE (n = 10) OR (n > a)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n % 2
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (21, NULL, 'comnf')
INSERT INTO t1 (id, v, name) VALUES (23, 15, 'k'), (-1, 19, 'yea')
SELECT n FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -46, 'ab')
SELECT id AS al0 FROM t1 WHERE NOT (id >= id)
DELETE FROM t1 WHERE ('ukn' || name = 'emt') OR (NOT (name < name))
SELECT name, v, name FROM t1 WHERE (name IS NOT NULL) AND (NOT (v <= 23))
DELETE FROM t3 WHERE s = s
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (22, NULL)
COMMIT
SELECT k - 1 AS al0, k, k FROM t3 WHERE k >= 1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, k + 2 AS al1 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (12, 'k'), (17, 'xzzoo'), (18, 'vbc')
UPDATE t3 SET s = s || 'jbl' WHERE s IS NOT NULL
DELETE FROM t2 WHERE ((n <= n) OR (a % 2 <> -42)) OR (c <= 'cw')
ROLLBACK
BEGIN
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT n % -3 AS al0, b FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 24, 'gorj')
COMMIT
BEGIN
DELETE FROM t3 WHERE s IS NULL
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'oakh'), (28, 24, 'q'), (10, 16, 'dvukm')
SELECT name, v, v FROM t1
SELECT id / 3 AS al0, name, name FROM t1 WHERE NOT (NOT (v - 5 <> 26))
INSERT INTO t3 (k, s) VALUES (7, 'lg'), (18, NULL), (3, 'iobf')
DELETE FROM t3 WHERE (k <= 35) OR ((-21 <> -1) AND (s IS NULL))
UPDATE t1 SET name = name || 'hfaj', v = v + 8 WHERE NOT (id IS NOT NULL)
INSERT INTO t3 (k) VALUES (23)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, 6, 'ztzhl'), (11, NULL, 'h'), (27, -2, NULL)
SELECT k FROM t3 WHERE k + 9 <> -8
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = 'eej', n = 41 WHERE c || 'g' <= 'hc'
DELETE FROM t2 WHERE ((n - 8 > -8) OR (n <= n)) AND ((n <= 10) AND (c IS NULL))
UPDATE t2 SET n = n % 7 WHERE ((a < b) OR (c < c)) OR (b = -20)
UPDATE t1 SET v = v % -3, name = name || 'pgg'
SELECT * FROM t2 WHERE ((c = c) OR (b % 7 <= 8)) OR ((b % 2 = -10) AND (c <> c))
INSERT INTO t3 (k, s) VALUES (30, 'oxghe')
SELECT * FROM t3 WHERE (NOT (s > s)) OR (k < k)
SELECT v FROM t1 WHERE ((v % 3 >= 17) OR (id IS NOT NULL)) OR (NOT (name = name))
UPDATE t1 SET v = v + 6, name = 'fzjp' WHERE ((name = name) AND ('thvoz' || name <= 'tu')) OR (NOT (name < name))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, NULL, NULL), (3, 0, NULL, 'p'), (4, 1, -1, 'ahl')
INSERT INTO t3 (k, s) VALUES (3, 'zsz'), (23, 'iz'), (27, 'gflp')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t3 SET s = 'l' WHERE s <= s
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v, name, v FROM t1
DELETE FROM t1 WHERE NOT ((v = id) OR (11 = 32))
SELECT s, k AS al1 FROM t3 WHERE ((k <> k) AND (s > s)) OR (k < k)
SELECT * FROM t3 WHERE NOT ((-39 <= 44) AND (s > 'xvsl'))
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -30, 'ndrfv')
INSERT INTO t3 (k) VALUES (24)
SELECT a FROM t2 WHERE ((a <> b) OR ('p' = 'he')) OR ((n >= a) AND (a - 3 = 15))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (23, NULL), (22, 'afqvz'), (7, 'njcw')
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -14, 'a'), (5, 1, NULL, 'zuuu')
INSERT INTO t1 (id, v, name) VALUES (24, 36, 'sep'), (40, NULL, 'hpylh')
SELECT * FROM t2 WHERE c = c
SELECT v + 6 AS al0, v + 1 AS al1 FROM t1 WHERE id % -3 <> 6
SELECT n, b, n AS al2 FROM t2 WHERE NOT ((a >= -15) OR (b < 12))
SELECT a, a FROM t2 WHERE ((b IS NULL) AND (-45 < 7)) AND ('nyle' = 'g')
SELECT 16 AS al0 FROM t2
INSERT INTO t3 (k, s) VALUES (1, NULL), (9, 'yq'), (28, 'jbr')
COMMIT
INSERT INTO t3 (k, s) VALUES (15, 'haa'), (7, 'sk'), (21, 'rldm')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id + 6 AS al0, id % -3 FROM t1 WHERE id < id
SELECT a / 2 AS al0 FROM t2 WHERE ((n * 3 > -41) AND (n >= a)) AND (c <> c)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -19, 'az'), (4, 6, 11, 'ar'), (5, 6, 31, 'josl')
SELECT v FROM t1 WHERE (name IS NULL) OR (id - 5 = 0)
DELETE FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE NOT (c < c)
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -42, 'afs'), (3, 6, -45, 'gu')
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -11, NULL)
UPDATE t1 SET name = 'smwg', v = v + 8
INSERT INTO t3 (k, s) VALUES (21, NULL), (0, 'fkq'), (6, 'getgs')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (11, NULL, NULL)
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 19, 'jtts'), (2, 1, 41, 'xa'), (0, 0, -50, 'kx')
SELECT 16 AS al0, c, c FROM t2 WHERE n <= 42
UPDATE t1 SET name = name || 'kyf', v = v - 3 WHERE v * 3 < -42
INSERT INTO t1 (id, v, name) VALUES (4, -34, 'fz'), (13, -18, 'fvsjj'), (11, -43, 'lr')
UPDATE t1 SET name = 'tu', v = v + 5 WHERE id <= -33
UPDATE t3 SET s = 'mq' WHERE (k IS NOT NULL) OR ((k - 3 < -22) AND (s <= s))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'ogbcu'
COMMIT
BEGIN
UPDATE t3 SET s = s || 'oo' WHERE (NOT (s IS NOT NULL)) OR (s > s)
INSERT INTO t3 (k) VALUES (27), (20), (13)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -15, 'p')
INSERT INTO t1 (id, v, name) VALUES (20, -46, NULL), (9, NULL, 'ft')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'v'), (3, 6, 2, 'vu'), (0, 5, NULL, 'z')
DELETE FROM t3 WHERE NOT (k = k)
SELECT * FROM t2 WHERE n IS NULL
SELECT * FROM t2 WHERE a <> a
INSERT INTO t1 (id, v, name) VALUES (-2, 37, 'xgntp'), (7, -46, 'ihhki'), (32, -43, NULL)
COMMIT
SELECT s FROM t3
BEGIN
UPDATE t3 SET s = s || 'b'
SELECT a FROM t2 WHERE c <> c
DROP TABLE IF EXISTS t3
SELECT s FROM t3 WHERE k + 2 <> 40
UPDATE t2 SET n = n - 1
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -10, 'oxdr'), (2, 2, -6, 'x')
SELECT k / -3 AS al0, k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -31, NULL)
DELETE FROM t2 WHERE ((c <= c) OR (n IS NULL)) OR ((c || 'c' <> 'w') OR (c IS NULL))
UPDATE t3 SET s = s || 'dt' WHERE s >= 'irqf'
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -29, NULL), (4, 2, -48, 'civm')
ROLLBACK
DELETE FROM t2 WHERE NOT (28 > 46)
BEGIN
UPDATE t2 SET n = n + 7
DELETE FROM t2 WHERE NOT ((b <> b) OR (c = c))
UPDATE t3 SET s = 'sc' WHERE (s >= 'v') AND (NOT (k * 3 <> -35))
UPDATE t3 SET s = s || 'resve' WHERE s < 's'
INSERT INTO t3 (k, s) VALUES (10, 'sp'), (16, 'agg')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -41, 'di')
ROLLBACK
BEGIN
DELETE FROM t1 WHERE v > v
INSERT INTO t3 (k, s) VALUES (13, 'skvjm'), (21, 'skx'), (23, 'b')
SELECT b + 5 AS al0, n, n % 7 FROM t2 WHERE NOT ((c || 'duls' <= 'wo') OR (32 <> 18))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k, k % 2 AS al1, k FROM t3 WHERE NOT ('qend' || s < 'xfps')
UPDATE t3 SET s = s || 'jj' WHERE s IS NULL
SELECT v, name, name FROM t1 WHERE ((name || 'jkp' >= 'alhuh') AND (v * 3 <= -47)) OR ((name <> name) AND (name >= name))
INSERT INTO t1 (id, v, name) VALUES (14, -5, NULL), (4, -29, 'pba'), (22, 40, 'lxqla')
COMMIT
BEGIN
SELECT v AS al0, name, id AS al2 FROM t1 WHERE NOT ((name <> name) AND ('kd' || name < 'edhau'))
UPDATE t3 SET s = 't'
SELECT k FROM t3 WHERE (s <> s) OR (NOT (k * 2 < -38))
SELECT k, k AS al1, k FROM t3 WHERE (k > 42) OR (NOT (k IS NULL))
INSERT INTO t3 (k) VALUES (11), (15), (4)
UPDATE t2 SET c = c || 'ir', n = n + 1
SELECT name, name FROM t1 WHERE ((name <> 'neqx') AND (id >= v)) OR (('c' > 'pnsf') AND (v + 8 >= -6))
INSERT INTO t1 (id, v, name) VALUES (39, -39, 'ez')
INSERT INTO t1 (id, v, name) VALUES (20, 40, NULL), (-2, 44, 'di'), (13, 1, 'y')
DELETE FROM t2 WHERE NOT (NOT (n = a))
INSERT INTO t3 (k, s) VALUES (20, 'nhv'), (16, 'yruu')
COMMIT
BEGIN
SELECT id AS al0 FROM t1
SELECT -25 AS al0, v AS al1, id AS al2 FROM t1 WHERE NOT (v % 3 > 33)
DROP TABLE IF EXISTS t3
DELETE FROM t2 WHERE (b <= a) AND ((c = c) OR (c > c))
SELECT a AS al0, a AS al1, b FROM t2 WHERE n * 2 <= 45
SELECT * FROM t2 WHERE (NOT (n % -3 < 36)) AND ((c > c) OR (b IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (26, 'mdham'), (24, 'xpl')
SELECT * FROM t2
ROLLBACK
INSERT INTO t3 (k, s) VALUES (5, 'k')
BEGIN
UPDATE t1 SET name = 'pj' WHERE name || 'zs' > 'eaimj'
INSERT INTO t3 (k, s) VALUES (3, 'ngur'), (30, 'undjt')
INSERT INTO t1 (id, v, name) VALUES (7, NULL, 'tf')
INSERT INTO t1 (id, v, name) VALUES (19, 31, 'eogr'), (8, 3, 'tz')
UPDATE t3 SET s = 'wo' WHERE (NOT (k IS NULL)) AND (k + 3 < -3)
DELETE FROM t1 WHERE name <= name
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -39, NULL), (3, 2, -22, 'vpha'), (0, 3, -44, 'erm')
INSERT INTO t1 (id, v, name) VALUES (23, 29, 'zp')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -18, 'jqt'), (1, 3, 8, 'hyj'), (5, 1, 44, 'bkpw')
COMMIT
BEGIN
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 5, 'l'), (6, 6, 16, 'syk'), (3, 3, 28, NULL)
SELECT name FROM t1 WHERE NOT (NOT (name > name))
INSERT INTO t1 (id, v, name) VALUES (26, 36, 'boa')
UPDATE t2 SET c = c || 'tuefs', n = n + 8 WHERE ((c > c) OR (a < a)) AND (NOT (c <> c))
INSERT INTO t1 (id, v, name) VALUES (14, 31, 'u'), (40, 5, 'et')
SELECT v, name, id + 6 AS al2 FROM t1 WHERE ((name IS NOT NULL) OR (id < id)) AND (NOT (v = id))
SELECT s, k FROM t3 WHERE (s <> 'o') AND ((k % -3 < -28) OR (k <= k))
INSERT INTO t3 (k) VALUES (0), (24), (21)
DELETE FROM t3 WHERE s IS NULL
SELECT c FROM t2 WHERE a > 23
COMMIT
INSERT INTO t3 (k) VALUES (13)
SELECT n AS al0, c FROM t2 WHERE ((c IS NOT NULL) OR (c || 'eqe' <= 'na')) OR (c <> c)
SELECT name FROM t1 WHERE v <> -35
BEGIN
SELECT b % -3 FROM t2 WHERE c IS NOT NULL
INSERT INTO t3 (k, s) VALUES (0, 'e'), (2, 'vhvz')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT id, v FROM t1 WHERE 'r' < 'ubdk'
DELETE FROM t1
UPDATE t2 SET n = n % 7
UPDATE t3 SET s = 'iin' WHERE ((k >= k) AND (k = k)) AND (k IS NULL)
INSERT INTO t1 (id, v, name) VALUES (8, -1, 'dycg')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'd' WHERE 'yp' < 'cuouv'
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, NULL, NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
INSERT INTO t3 (k) VALUES (7), (18)
UPDATE t2 SET n = -15, c = 'endst' WHERE (n <= -27) OR ((b + 6 > -2) OR (a + 8 = 35))
BEGIN
DELETE FROM t2 WHERE (NOT (b <= b)) AND (40 = -25)
UPDATE t2 SET c = c || 'oma', n = 4
SELECT a, c, c FROM t2 WHERE NOT (c > c)
SELECT s, k FROM t3 WHERE k = k
COMMIT
UPDATE t3 SET s = s || 's' WHERE k = 29
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v + 5 WHERE id >= id
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -31, 'wr'), (1, 5, 3, 'zy')
COMMIT
SELECT * FROM t1 WHERE 'yf' <= 'ce'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE a > b
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -8, 'fw')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 7, 'qdmrz'), (2, 6, 10, 'x')
SELECT c, a FROM t2
SELECT -2 AS al0, name, id - 2 AS al2 FROM t1
SELECT s, k, k + 3 AS al2 FROM t3 WHERE ((-22 < 16) OR ('y' || s <= 'kvr')) AND (s = s)
UPDATE t3 SET s = 'kyzjz'
DELETE FROM t1 WHERE NOT (id < id)
INSERT INTO t3 (k, s) VALUES (8, 'evlwj'), (22, 'cuxqo'), (2, 'umbpi')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (34, 43, 'jgj'), (14, -14, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (26, 'oxhrf')
SELECT b FROM t2 WHERE (n IS NOT NULL) AND (n < -40)
INSERT INTO t1 (id, v, name) VALUES (3, 6, 'uqd'), (31, 13, 'l'), (20, -40, 'yjtm')
INSERT INTO t3 (k, s) VALUES (11, 'abue'), (28, 'klkfw'), (21, 'nsdg')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -33, NULL), (5, 1, NULL, 'sbbd'), (5, 4, NULL, 'zde')
SELECT b FROM t2
SELECT * FROM t1 WHERE id % 3 < 34
UPDATE t1 SET name = NULL, v = v + 4 WHERE name IS NULL
SELECT * FROM t2 WHERE n = n
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (29, 'rwilx'), (26, 'lrz'), (5, 'q')
SELECT k + 8, k FROM t3 WHERE s <> s
SELECT id, name FROM t1 WHERE v <= -41
UPDATE t1 SET name = name || 'lw', v = v - 7 WHERE (v IS NULL) OR (name IS NOT NULL)
SELECT n + 2 AS al0, b FROM t2
SELECT k % 3 AS al0, k, s FROM t3
INSERT INTO t3 (k, s) VALUES (3, 'om')
UPDATE t2 SET c = 'wt' WHERE NOT (c IS NOT NULL)
UPDATE t2 SET n = n % -3, c = c || 'q' WHERE NOT ((n * 3 <= 16) OR (a = -12))
SELECT k, k + 9, k FROM t3 WHERE (NOT (s = 'fi')) OR (k % 3 <= 1)
COMMIT
UPDATE t1 SET v = v + 5 WHERE v + 7 >= 21
BEGIN
UPDATE t1 SET name = 'v', v = v - 4 WHERE v - 7 < -6
INSERT INTO t3 (k) VALUES (9), (24)
SELECT name, id FROM t1 WHERE NOT ((name IS NULL) AND ('p' || name < 'cmpq'))
INSERT INTO t3 (k, s) VALUES (8, 'fqyq'), (15, 'eb'), (0, 'rn')
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'et'), (36, NULL, 'wlfni')
SELECT k + 3 AS al0, s, k % 2 AS al2 FROM t3 WHERE k + 1 >= -31
INSERT INTO t1 (id, v, name) VALUES (2, -29, 'jk')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, NULL, 'zjpob'), (6, 5, 39, NULL), (1, 5, 24, NULL)
UPDATE t3 SET s = s || 'z' WHERE k > -8
INSERT INTO t1 (id, v, name) VALUES (1, NULL, 'md'), (1, 27, 'i'), (23, -28, NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
DELETE FROM t3 WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -13, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -22, 'a')
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -37, 'ezwom'), (6, 1, NULL, 'f'), (0, 1, 39, 'rad')
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'kbx'), (-3, -21, 'a'), (39, -32, 'rcdh')
INSERT INTO t1 (id, v, name) VALUES (21, 21, 'zfgwm'), (4, 13, 'bc'), (26, NULL, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (33, -26, 'qnrsw')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT s, s FROM t3
UPDATE t3 SET s = s || 'zwdm'
DELETE FROM t3 WHERE (k > -31) AND ((s IS NULL) AND (s || 'hrla' > 'svj'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1 WHERE name > 'yutt'
UPDATE t1 SET v = v - 8 WHERE (name >= 'yb') OR (id IS NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 6, NULL), (3, 1, -36, 'gigf'), (2, 3, 24, 'gdyic')
SELECT k, k FROM t3 WHERE k < k
INSERT INTO t3 (k) VALUES (26)
SELECT id FROM t1 WHERE (NOT (name IS NULL)) AND (v % 3 <> -14)
SELECT * FROM t1 WHERE NOT (id <= -12)
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 26, 'f'), (6, 6, -46, 'bnxk')
UPDATE t1 SET v = -32, name = name || 'rnnwi'
INSERT INTO t1 (id, v, name) VALUES (13, 17, 'yp'), (8, -1, 'lxgrn'), (8, 16, 'oco')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -6, 'ofxuf')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -28, 'jb'), (4, 4, 32, 'n'), (1, 2, -42, 'fiwfb')
SELECT id AS al0, name, id FROM t1 WHERE NOT (NOT ('ws' || name < 'cwvv'))
DELETE FROM t1 WHERE name <> name
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (10, 'khy'), (25, 'lur')
UPDATE t3 SET s = 'gakgb' WHERE NOT ((s > s) AND (-8 <= 29))
SELECT k, k, s FROM t3 WHERE ((s IS NULL) OR (k < -32)) AND (NOT (s IS NULL))
SELECT v / 2, v AS al1, id + 1 AS al2 FROM t1 WHERE (id > v) AND (NOT (v + 4 > 33))
UPDATE t3 SET s = s || 'b' WHERE NOT ((k > 29) AND (k < k))
SELECT a + 2 AS al0, c FROM t2 WHERE NOT (c || 'r' < 'j')
DELETE FROM t1 WHERE id <> id
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (5, -40, 'wgr'), (-2, 30, 'pdxdo'), (24, 9, 'kahsx')
SELECT c FROM t2
INSERT INTO t3 (k, s) VALUES (27, NULL), (24, 'wfxv'), (6, 'jkgr')
ROLLBACK
SELECT id, v - 5, id + 8 FROM t1
UPDATE t2 SET n = 24, c = c || 'v'
BEGIN
DELETE FROM t3
UPDATE t1 SET v = v % 3, name = 'riait' WHERE id + 3 <> 11
COMMIT
BEGIN
UPDATE t3 SET s = 'ky' WHERE ((k IS NOT NULL) OR ('mammq' || s >= 'tee')) AND ((k > k) AND (k < -33))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -33, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT s, k, k / -3 FROM t3 WHERE k - 2 < 3
SELECT k AS al0 FROM t3 WHERE 'nnj' > 'bs'
INSERT INTO t1 (id, v, name) VALUES (32, NULL, NULL), (3, NULL, 'x')
INSERT INTO t1 (id, v, name) VALUES (0, 46, 'xme')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET name = 'b'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (9, -48, 'e')
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -2, 'dnm'), (6, 5, 45, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
DELETE FROM t3 WHERE s || 'hel' > 'se'
SELECT name, v FROM t1 WHERE NOT (id IS NOT NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (37, NULL, 'udy'), (25, -2, 'gss'), (33, 14, NULL)
COMMIT
BEGIN
SELECT n + 9, b + 6 FROM t2 WHERE c <> c
INSERT INTO t3 (k, s) VALUES (13, 'ma'), (6, 'ggf')
SELECT k / 3 AS al0, k, k + 1 FROM t3 WHERE k % 3 >= 9
DELETE FROM t3 WHERE k < 35
DELETE FROM t1
COMMIT
BEGIN
SELECT c FROM t2 WHERE NOT (c IS NOT NULL)
UPDATE t3 SET s = 'wri'
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -9, 'ug'), (3, 6, 38, 'b'), (4, 1, -26, 'b')
DELETE FROM t2 WHERE NOT ((a < b) AND (c <> c))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -20, 'sv'), (4, 5, NULL, NULL)
SELECT name, id % 7 AS al1 FROM t1
INSERT INTO t1 (id, v, name) VALUES (23, 19, 't')
DELETE FROM t3 WHERE NOT (k + 7 >= 6)
SELECT a, a FROM t2 WHERE n - 4 < 7
INSERT INTO t1 (id, v, name) VALUES (15, 27, NULL)
COMMIT
BEGIN
SELECT * FROM t3
SELECT id AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'wt')
SELECT v, id AS al1 FROM t1
INSERT INTO t3 (k, s) VALUES (25, 'jmkb')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -8, 'u')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, NULL, 'vxhjp'), (0, 5, -49, NULL)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t2 WHERE ((n = b) OR (b < -31)) AND (NOT (c || 'eoxlw' < 'vdbbl'))
INSERT INTO t1 (id, v, name) VALUES (15, 49, NULL), (5, -37, 'nqja')
DROP TABLE IF EXISTS t3
SELECT -35 FROM t1 WHERE v IS NOT NULL
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, 1, 'ruos'), (1, -24, 'fbqn'), (18, NULL, 'bb')
DELETE FROM t1 WHERE ((v + 7 <> 3) OR (id <> -7)) OR (v = -2)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t2 WHERE b < a
ROLLBACK
BEGIN
SELECT * FROM t3 WHERE ((k - 8 < 21) AND (s <= s)) OR ((k > -37) OR (k = k))
UPDATE t2 SET n = n + 5, c = 'uef' WHERE a >= n
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -40, 'i')
SELECT * FROM t3 WHERE k % 7 <= -31
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'nf'), (3, 24, NULL)
UPDATE t1 SET v = v + 5, name = name || 'fnfxy' WHERE v <> -3
DELETE FROM t2 WHERE a <> -41
DELETE FROM t2 WHERE (NOT ('le' || c <= 'qqxdh')) AND (b > -4)
SELECT a FROM t2 WHERE c > c
DROP TABLE t2
ROLLBACK
UPDATE t2 SET c = 'ebo' WHERE b + 3 < 2
BEGIN
SELECT v, v + 4, id - 8 FROM t1
UPDATE t1 SET name = name || 'jt' WHERE v <= id
UPDATE t3 SET s = 'cotml' WHERE (NOT (k < 47)) AND (s IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'dobe'), (5, 4, 46, 'jpwr'), (1, 2, -3, 'q')
INSERT INTO t1 (id, v, name) VALUES (27, -7, NULL), (27, 0, 'x')
UPDATE t3 SET s = s || 'mfxl'
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -6, 'bvn'), (5, 4, 11, 'skqn')
DELETE FROM t3
SELECT * FROM t2 WHERE NOT ((c < c) AND ('irtd' < 'wc'))
SELECT id FROM t1
SELECT v + 7 AS al0, name, name FROM t1
COMMIT
BEGIN
UPDATE t3 SET s = s || 'ta' WHERE (k + 5 >= 25) AND ((k >= k) AND (s <> s))
INSERT INTO t1 (id, v, name) VALUES (1, NULL, 'xfjwq')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT id - 3 FROM t1
DELETE FROM t3 WHERE (k * 2 < -22) AND (k % -3 >= -4)
SELECT * FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k, k + 7 FROM t3 WHERE k <= k
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 35, 'vm')
INSERT INTO t3 (k) VALUES (7)
DELETE FROM t1 WHERE name = name
INSERT INTO t3 (k, s) VALUES (14, 'an'), (4, 'g'), (29, 'cedyd')
SELECT c, c FROM t2 WHERE b IS NOT NULL
SELECT n FROM t2 WHERE NOT (NOT (c = c))
UPDATE t1 SET name = 'jpdi' WHERE (NOT (id <> v)) OR (name > 'ajyu')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'runm')
SELECT -45 AS al0 FROM t3 WHERE (s > s) OR (k <> k)
UPDATE t1 SET v = v % 2, name = name || 'hk' WHERE id IS NOT NULL
SELECT id % 2 AS al0, v / 7 AS al1 FROM t1 WHERE NOT ((name > name) OR (name || 'u' > 'kjvoh'))
SELECT id, id % 2 AS al1 FROM t1
INSERT INTO t1 (id, v, name) VALUES (36, 4, 'afxnh'), (0, -10, NULL)
DELETE FROM t1 WHERE NOT ((id <= 38) AND (id <= id))
UPDATE t2 SET n = n + 6, c = 'qhdqz' WHERE NOT (a > -12)
SELECT 35, v, id FROM t1 WHERE id * 2 > 14
DELETE FROM t3 WHERE ((k < k) AND (k < k)) OR (s IS NOT NULL)
INSERT INTO t3 (k) VALUES (21), (27)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, 28, 'tjl')
SELECT id % 2 AS al0, v + 5, name FROM t1 WHERE name > 'mq'
INSERT INTO t1 (id, v, name) VALUES (-2, NULL, 'wcv')
DELETE FROM t2 WHERE ('f' || c >= 'verg') OR (b <> b)
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -21, 'lmzig')
UPDATE t3 SET s = s || 't' WHERE NOT (NOT (k = -19))
DELETE FROM t1 WHERE name < name
UPDATE t1 SET name = name || 'uzgwf' WHERE v < id
UPDATE t1 SET name = 'c' WHERE NOT (NOT (id <> 44))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (34, NULL, 's'), (13, NULL, 'cpe')
COMMIT
UPDATE t3 SET s = 'rl' WHERE s >= s
BEGIN
SELECT c, n AS al1, b + 8 AS al2 FROM t2 WHERE (c > c) AND (c >= c)
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (14, 48, 'kaldw')
UPDATE t2 SET c = c || 'g', n = n + 9 WHERE (NOT (b < a)) AND (33 <> -34)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (8, 23, 'u'), (33, -30, 'te'), (28, -28, 'sg')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t1 SET v = v + 5 WHERE 'f' || name < 'qqk'
SELECT id AS al0, v, id FROM t1 WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (20, NULL, 'rkey')
UPDATE t3 SET s = 'yol' WHERE s IS NULL
SELECT k, k + 9, k + 9 FROM t3 WHERE NOT (k > 7)
COMMIT
BEGIN
UPDATE t1 SET v = -15, name = 'lh' WHERE v IS NOT NULL
INSERT INTO t3 (k, s) VALUES (16, NULL), (9, 'atugp'), (24, 'jdk')
SELECT id / -3, v + 7, v + 4 FROM t1 WHERE (NOT (id % 2 > -16)) AND ((v = id) AND ('podq' <= 'c'))
INSERT INTO t1 (id, v, name) VALUES (-4, -38, 'ippoa'), (34, -18, 'penkf'), (40, NULL, 'hmso')
COMMIT
UPDATE t3 SET s = s || 'wu' WHERE (k + 5 < -36) AND (s < s)
BEGIN
SELECT s FROM t3 WHERE ('bscj' <> 'wx') AND ((k >= k) OR (s < s))
UPDATE t3 SET s = 'aaew' WHERE NOT ((s || 'jia' <= 'xvj') AND (k IS NULL))
UPDATE t1 SET name = name || 'a', v = v + 7
COMMIT
SELECT s, k % 7 AS al1 FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k FROM t3 WHERE (NOT ('kjqsz' || s >= 'wuzzq')) OR (k < k)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 22, 'yzgsc')
UPDATE t1 SET v = -48, name = NULL
SELECT v, name FROM t1 WHERE name || 'aslw' <> 'vdur'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2
UPDATE t2 SET c = c || 'ltz' WHERE (('fmyus' || c <> 'tssxx') OR (a <> 45)) OR (NOT (n > b))
SELECT n AS al0 FROM t2 WHERE c <= c
INSERT INTO t1 (id, v, name) VALUES (0, 28, 'htcnf'), (28, 14, 'zheiv'), (11, 18, 'ygzbe')
DELETE FROM t2 WHERE NOT (c <= c)
SELECT * FROM t3 WHERE s IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -46, 'qscj'), (4, 5, -14, 'c')
UPDATE t2 SET n = n % 2 WHERE (NOT (a <> -7)) AND (c IS NOT NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id FROM t1 WHERE id = v
SELECT n - 7 AS al0, c, n % 2 AS al2 FROM t2
UPDATE t3 SET s = 'ijmo'
DELETE FROM t2 WHERE (a * 3 < -19) OR (c = c)
UPDATE t3 SET s = s || 'z' WHERE NOT (NOT (k > k))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, NULL, 'jdh'), (0, 4, 3, 'jlw'), (3, 5, -7, 'rwgnc')
SELECT id, v FROM t1
SELECT * FROM t2
DELETE FROM t2
INSERT INTO t3 (k) VALUES (24), (6)
SELECT k, s FROM t3
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k, s FROM t3
UPDATE t3 SET s = 'n'
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -8, 'rlmq'), (5, 4, 50, 'ot')
UPDATE t3 SET s = 'otm' WHERE s IS NULL
SELECT b + 8, a AS al1, c FROM t2
COMMIT
BEGIN
SELECT name FROM t1 WHERE ('gtywn' || name <= 'yw') OR (id >= id)
UPDATE t2 SET c = 'imtpl', n = 50 WHERE ((b + 6 < 28) OR (c >= 'cjt')) AND ((c <= c) AND (c <= c))
UPDATE t1 SET v = v + 2, name = name || 'qijh'
INSERT INTO t3 (k, s) VALUES (8, 'cdp'), (15, 'oreso'), (23, 'kjc')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t2 SET c = c || 'tnrt'
SELECT * FROM t2
COMMIT
BEGIN
UPDATE t2 SET n = -13 WHERE (c <= c) OR (NOT (c IS NOT NULL))
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (5, -13, 'cwcc'), (33, -31, 'na'), (38, -1, 'vk')
UPDATE t1 SET v = v - 8
UPDATE t2 SET n = n + 2, c = 'wxvk'
SELECT k, k FROM t3 WHERE (k >= 11) OR (s = s)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -1, 'hljs'), (2, 6, 45, 'oi'), (0, 5, -4, 'rdyni')
SELECT k, k + 2 AS al1 FROM t3 WHERE s > s
SELECT k + 8 AS al0 FROM t3 WHERE (('u' <> 'wtt') OR (k + 6 < 45)) AND ((k + 2 >= 31) OR ('ko' || s < 'ph'))
DELETE FROM t2 WHERE (n - 2 <= 47) AND (c <= c)
DELETE FROM t2
INSERT INTO t3 (k) VALUES (26), (30)
UPDATE t3 SET s = s || 'j' WHERE (NOT (k >= k)) AND ((s || 'zzvt' <> 'vvg') OR (k < k))
INSERT INTO t3 (k, s) VALUES (22, 'iala')
COMMIT
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -38, 'agspb'), (5, 1, -3, 'lnwib')
BEGIN
UPDATE t1 SET name = 'yxd', v = v - 3 WHERE ((name >= name) OR (v >= -30)) OR (NOT (v < v))
DELETE FROM t3 WHERE (NOT (k <> k)) AND (NOT (k <= k))
DROP TABLE IF EXISTS t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT name, id, 19 AS al2 FROM t1
UPDATE t3 SET s = s || 'jj' WHERE 42 > 48
SELECT v % 7, id FROM t1 WHERE id + 6 = 30
UPDATE t1 SET name = 'ylxg', v = v % 3
UPDATE t2 SET n = 41 WHERE (NOT ('y' || c <> 'jrfx')) OR (NOT ('ipigf' || c <= 'nkz'))
ROLLBACK
INSERT INTO t3 (k, s) VALUES (6, 'pm'), (18, 'yarhj'), (1, NULL)
INSERT INTO t1 (id, v, name) VALUES (2, 17, 'nli')
BEGIN
DELETE FROM t2
DELETE FROM t1
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (2, 15, 'qv'), (15, -22, 'qw')
UPDATE t3 SET s = 'ggorr' WHERE ((s || 'aax' < 'ait') AND (k >= -13)) AND (-3 <= -19)
COMMIT
BEGIN
SELECT id % 7 AS al0, name, v AS al2 FROM t1 WHERE ((v * 3 >= 36) AND (id <= -45)) AND (v <> v)
SELECT * FROM t1 WHERE (name IS NOT NULL) OR (name <= name)
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 21, 'c'), (2, 1, -2, NULL)
UPDATE t2 SET n = n % -3 WHERE a <> -19
SELECT s, k + 9 FROM t3 WHERE ((k - 1 <> 7) OR (48 <= -43)) OR (k * 2 < 44)
UPDATE t1 SET v = v + 5, name = 'psjk' WHERE name >= name
INSERT INTO t3 (k, s) VALUES (5, 'csyby'), (30, 'raxnp'), (1, 'b')
COMMIT
SELECT name, name, name FROM t1 WHERE (NOT (id > -5)) AND (id * 2 < -15)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE (a IS NULL) OR ((c <= 'ncalk') OR (n IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -10, 'cosjz'), (5, 4, 2, 'do'), (3, 5, 4, 'ig')
SELECT s, -26 AS al1, k FROM t3 WHERE ((k > -36) AND (k IS NULL)) OR (('aes' || s >= 'jv') AND (k >= k))
UPDATE t3 SET s = 'o'
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -45, 'sijf')
SELECT n, a / 3 FROM t2 WHERE b IS NULL
DELETE FROM t2 WHERE (a > -4) OR ((b = -24) AND (a <= b))
COMMIT
BEGIN
SELECT c, c, b FROM t2 WHERE ((n = 4) AND (a > 4)) OR ((b = a) AND (-40 = -41))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -5, 'p'), (1, 5, -11, 'ypkke'), (4, 1, -10, 'l')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT 41, b, a FROM t2 WHERE c <= c
INSERT INTO t3 (k, s) VALUES (18, 'bz'), (24, 'uvjw'), (15, 'zn')
DELETE FROM t2 WHERE 'bwikl' || c = 'v'
UPDATE t1 SET name = name || 'fjld', v = v - 3 WHERE (('jotq' <= 'lnn') OR (name IS NULL)) OR (name || 'mbgsu' <> 'roehl')
SELECT name, v FROM t1 WHERE v > -48
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -50, 'redn')
DELETE FROM t2
SELECT name, v % 7 FROM t1 WHERE id < v
UPDATE t3 SET s = s || 'hcb' WHERE 'oi' > 'ip'
SELECT id + 5 AS al0, id + 9 AS al1 FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE 'sh' = 'noog'
SELECT b + 9 AS al0, n AS al1, c FROM t2
SELECT -50 AS al0, id / 2, id AS al2 FROM t1 WHERE v > 30
INSERT INTO t3 (k) VALUES (3), (24)
DELETE FROM t3 WHERE (s >= s) OR ((s || 'snogj' < 'rhxb') AND (k + 4 > -45))
INSERT INTO t3 (k, s) VALUES (19, 'glrud')
INSERT INTO t3 (k) VALUES (0), (7)
INSERT INTO t1 (id, v, name) VALUES (11, 15, 'vm'), (11, 41, 'b')
INSERT INTO t1 (id, v, name) VALUES (12, 19, 'z'), (24, NULL, 'h'), (40, 7, 'cm')
SELECT a / 3 FROM t2
INSERT INTO t1 (id, v, name) VALUES (24, 27, 'dz'), (33, -35, 'kihn')
COMMIT
BEGIN
DROP TABLE IF EXISTS t3
INSERT INTO t1 (id, v, name) VALUES (19, -30, 'h'), (34, -44, 'vwjv'), (8, 25, 'gf')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 21, 'xlruk'), (3, 6, 48, 'lvit')
COMMIT
BEGIN
SELECT * FROM t2 WHERE b = 42
DELETE FROM t2 WHERE NOT (a >= 21)
COMMIT
BEGIN
UPDATE t1 SET v = -48, name = 'yl' WHERE ((name <> name) OR (id <> -42)) AND (v < -19)
DELETE FROM t2 WHERE NOT ((b - 9 = -43) AND (a <= a))
DELETE FROM t1 WHERE ((name <> name) AND (id + 2 <= 24)) AND ((v >= -30) AND (name < name))
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (15, 43, 'o'), (14, -10, 'iesx'), (33, -41, 'ark')
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (24, -36, 'rr'), (25, 31, 'unth')
DELETE FROM t2 WHERE (NOT ('vd' <> 'efndx')) AND ((b > n) OR (a = n))
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -48, 'u'), (5, 0, -25, 'ia'), (6, 2, 29, 'ga')
BEGIN
UPDATE t2 SET n = n + 5, c = c || 'evyx'
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'qylg'), (0, -20, 'hvc'), (10, -39, 'uqhd')
SELECT k, k + 2 FROM t3 WHERE 'exjys' <= 'bze'
COMMIT
INSERT INTO t3 (k, s) VALUES (0, 'wyq')
BEGIN
SELECT k % 3, k - 8, s FROM t3 WHERE NOT ((k IS NOT NULL) AND (k >= -36))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE ((v = v) AND (id > -35)) OR (name = 'rhmnn')
SELECT k FROM t3 WHERE (NOT (s IS NULL)) OR (k <= -33)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (8)
UPDATE t3 SET s = s || 'vtbu'
UPDATE t1 SET name = name || 'ndax' WHERE name <= name
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'mpj' WHERE v <= v
DELETE FROM t2 WHERE NOT ((n + 9 < -13) OR ('hehxb' || c >= 'qin'))
INSERT INTO t1 (id, v, name) VALUES (-2, 28, 'fs'), (13, -17, 'exe'), (37, 22, 'mygc')
INSERT INTO t1 (id, v, name) VALUES (3, -42, 'y'), (-1, 41, 'uv')
UPDATE t1 SET name = 'u'
UPDATE t1 SET name = 'qxgxg' WHERE ((v IS NOT NULL) OR (name <= name)) AND ((v IS NOT NULL) OR (id IS NULL))
UPDATE t1 SET name = name || 'sgrj' WHERE id - 9 >= 45
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'ji'), (-3, -36, 'xnndr'), (24, 25, 'z')
SELECT * FROM t2 WHERE a + 7 <> 18
UPDATE t1 SET v = v + 8
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, NULL, 'bws'), (3, 3, 38, 'y')
BEGIN
UPDATE t1 SET v = v % 7
SELECT c FROM t2 WHERE c >= 'ltjc'
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -27, 'oq')
UPDATE t3 SET s = s || 'kb' WHERE s IS NULL
SELECT k, k - 3 AS al1 FROM t3 WHERE s <= s
DELETE FROM t2 WHERE b IS NULL
UPDATE t2 SET n = 40 WHERE n > b
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (39, 33, 'zgrfs'), (16, 10, 'sf')
INSERT INTO t1 (id, v, name) VALUES (24, 25, 'qwac')
UPDATE t3 SET s = 'uo'
UPDATE t1 SET v = 7, name = name || 't' WHERE v <= id
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, -49, 'lndp'), (10, 25, 'k'), (23, -22, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, n / -3 AS al1, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (32, -22, 'foob'), (27, -38, 'p'), (4, 37, 'rua')
SELECT c, a AS al1, n AS al2 FROM t2 WHERE (NOT (c || 'hgukn' <= 'l')) AND (a <> 40)
INSERT INTO t3 (k, s) VALUES (8, 'ou'), (27, NULL), (1, 'as')
INSERT INTO t3 (k, s) VALUES (28, 'w'), (28, 'oahos')
INSERT INTO t3 (k, s) VALUES (18, 'zw'), (22, 'oj')
UPDATE t1 SET name = name || 'e' WHERE id % 3 = 18
UPDATE t3 SET s = 'lqtvk' WHERE s IS NOT NULL
DELETE FROM t2 WHERE ((n > n) OR (n = a)) AND (a IS NULL)
SELECT s, k - 1, 34 AS al2 FROM t3 WHERE s > s
SELECT * FROM t1 WHERE ((v + 5 <= -49) OR (id = -25)) AND (name = 'oij')
COMMIT
BEGIN
DELETE FROM t1 WHERE (id >= id) OR (name <= name)
UPDATE t3 SET s = s || 'dce' WHERE k + 9 = 13
INSERT INTO t1 (id, v, name) VALUES (34, -1, NULL), (-4, NULL, 'a'), (19, -13, 'u')
SELECT id, v FROM t1 WHERE NOT (v <> 42)
DELETE FROM t3 WHERE ('naga' || s = 'hdt') OR ((k <> -43) AND (s <> 'wwf'))
SELECT b AS al0, a / 7, n / -3 FROM t2 WHERE a >= n
UPDATE t3 SET s = 'qsc'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n, n / -3 AS al1 FROM t2
SELECT * FROM t2 WHERE (NOT (c < c)) AND (n IS NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'yuys' WHERE (s <> 'lhpmt') OR ('l' <= 'x')
COMMIT
SELECT k % 3 AS al0, k FROM t3 WHERE (s <> s) AND (s >= s)
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -34, 'lxm')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = 50 WHERE (NOT ('xpnn' || c > 'aul')) AND (NOT ('pwg' >= 'ovto'))
COMMIT
BEGIN
DELETE FROM t1 WHERE NOT (v + 2 = -24)
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'sw')
UPDATE t1 SET name = name || 'orms'
DROP TABLE IF EXISTS t3
INSERT INTO t3 (k, s) VALUES (6, 'wk'), (20, NULL)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT v % 2 AS al0, v, id + 1 AS al2 FROM t1 WHERE NOT ((name >= name) AND (v <= 1))
SELECT k, k FROM t3 WHERE k > -36
DELETE FROM t2 WHERE n + 3 > -7
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (9, -37, 'bllt'), (18, -10, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT name FROM t1 WHERE ((name = name) AND (name <= name)) OR (id - 8 > -39)
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -42, NULL)
SELECT b + 4, b FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -35, 'w')
SELECT * FROM t2 WHERE n >= 50
SELECT c, b % 2, 46 AS al2 FROM t2 WHERE (('mcewj' >= 'ecu') OR (c > c)) OR (NOT (a - 9 <> -41))
INSERT INTO t1 (id, v, name) VALUES (-4, 1, 'd'), (38, 39, 'vx')
SELECT k + 7, k % 7 AS al1, s FROM t3
SELECT v + 2, id + 9 AS al1 FROM t1 WHERE NOT (name > name)
UPDATE t1 SET v = v - 6, name = name || 'wywdj' WHERE (NOT (id = id)) OR (id IS NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = 46
UPDATE t1 SET v = v - 7, name = name || 'h'
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, NULL, 'osm'), (2, 5, 1, 'jlq'), (1, 0, -26, 'latfp')
DELETE FROM t2
SELECT * FROM t3
SELECT k % 3 AS al0, k, s FROM t3 WHERE (s > s) OR (('mr' || s <= 'flth') AND (k > 31))
SELECT * FROM t2 WHERE n < 45
SELECT n + 5, n AS al1, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (2, -36, NULL), (32, -22, 'uzndv'), (8, 29, 'dqlsa')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -43, 'ydtj'), (1, 6, 6, NULL), (4, 1, NULL, NULL)
DROP TABLE IF EXISTS t1
DELETE FROM t2 WHERE c <> c
SELECT a FROM t2 WHERE (NOT (-39 = -49)) OR ((-5 <> 27) OR (b < 24))
DELETE FROM t1
DELETE FROM t3 WHERE (s IS NULL) AND (('e' = 'dfr') AND (s IS NULL))
INSERT INTO t1 (id, v, name) VALUES (7, -35, 'p'), (19, 6, 'klyg'), (22, -17, 'unk')
SELECT v FROM t1 WHERE v + 1 = 20
COMMIT
BEGIN
DELETE FROM t2 WHERE NOT (NOT (n IS NOT NULL))
DELETE FROM t2 WHERE (35 = -16) OR ((a IS NULL) AND (n IS NOT NULL))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'mqvwy' WHERE NOT ((b >= 18) AND (a <> a))
SELECT * FROM t1 WHERE 'hnvq' || name >= 'ot'
SELECT id, v FROM t1 WHERE (NOT (v <= v)) AND (id >= -50)
INSERT INTO t3 (k, s) VALUES (0, 'ctse'), (16, 'sg')
INSERT INTO t1 (id, v, name) VALUES (5, 44, 'zjc'), (29, -32, NULL)
SELECT c, n FROM t2 WHERE ((n > b) OR (c <= 'tjngc')) OR (b > a)
UPDATE t1 SET name = 'pk', v = v + 1 WHERE v > v
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'enr')
BEGIN
DELETE FROM t1 WHERE v = 50
SELECT 16 AS al0 FROM t3 WHERE (s = s) OR (k >= 32)
UPDATE t1 SET name = 'jy'
SELECT c, 30 FROM t2 WHERE (b = a) OR (a > b)
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 8, 'fpbi')
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -38, 'aub'), (4, 4, -21, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, NULL, 'eapbz'), (6, 5, 48, 'pnjmi'), (6, 4, -16, 'btpe')
SELECT k, k % 7, k FROM t3 WHERE s = 'pbbul'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 4, 'xsfyu')
SELECT c FROM t2 WHERE c < c
DELETE FROM t1
SELECT id, name FROM t1 WHERE (id % 2 <= 20) AND (NOT (id IS NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (11, -28, 'ph'), (5, -28, 'bv'), (19, 19, 'oy')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 'nplfe'), (20, 'esv')
INSERT INTO t1 (id, v, name) VALUES (15, 42, 'kjvcu')
SELECT id + 1 AS al0 FROM t1
UPDATE t2 SET n = 0, c = c || 'txjp' WHERE c < c
INSERT INTO t3 (k) VALUES (16), (11), (9)
INSERT INTO t3 (k, s) VALUES (17, 'in'), (5, 'rwuq'), (5, 'b')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = n % -3
SELECT * FROM t1 WHERE id + 8 < 29
DELETE FROM t1 WHERE NOT ((name <= name) AND (id - 8 <> 19))
SELECT c, a AS al1 FROM t2 WHERE n IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (11, -4, 'krh'), (4, -37, 'irr'), (26, 25, NULL)
SELECT v AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (33, 4, 'hl'), (13, NULL, 'en'), (40, -39, NULL)
INSERT INTO t1 (id, v, name) VALUES (30, NULL, 'su'), (-4, -48, 'w'), (25, -46, 'qwi')
COMMIT
BEGIN
UPDATE t3 SET s = 'w' WHERE s > s
UPDATE t1 SET name = name || 'b'
SELECT s FROM t3 WHERE NOT ((k - 3 < -19) AND (k IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (2, 44, 'gc')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT k AS al0, k + 7 AS al1 FROM t3 WHERE NOT (NOT (16 > 43))
SELECT * FROM t3
UPDATE t3 SET s = s || 'vl'
UPDATE t3 SET s = 'ch' WHERE NOT ('ib' = 'fvxwp')
INSERT INTO t1 (id, v, name) VALUES (23, NULL, 'qk'), (17, -33, 'f'), (35, -39, 'wg')
SELECT k, s FROM t3
INSERT INTO t1 (id, v, name) VALUES (0, -33, 'swwn')
SELECT n, 28 FROM t2 WHERE b >= b
SELECT k - 7 FROM t3 WHERE NOT (s < s)
SELECT c, a % -3, c FROM t2
COMMIT
BEGIN
SELECT v, name, v FROM t1 WHERE id <= 5
INSERT INTO t3 (k) VALUES (30), (22), (9)
SELECT v FROM t1 WHERE NOT (name <> name)
UPDATE t1 SET v = v + 8, name = name || 'ltjzo' WHERE 'rnhk' = 'vtf'
DELETE FROM t1 WHERE id > 49
INSERT INTO t1 (id, v, name) VALUES (24, -44, 'mmesk')
INSERT INTO t3 (k, s) VALUES (23, 'h')
SELECT * FROM t2 WHERE b <= -46
INSERT INTO t3 (k, s) VALUES (9, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (24, 9, 'revsu'), (34, -44, 'vjcl'), (31, -46, 'wptci')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k - 2 FROM t3 WHERE NOT (('vra' || s <= 'xk') OR (k IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -8, 't'), (3, 3, 48, 'qlyph'), (2, 6, -23, 'srgzo')
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 24, 'ub')
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (4, 'uruf'), (29, 'f')
INSERT INTO t1 (id, v, name) VALUES (8, 44, 'biuqv'), (1, 42, 'dyhzq')
SELECT a FROM t2 WHERE 'e' || c = 'wnzyj'
SELECT * FROM t2 WHERE NOT (NOT (c > 'vsdtd'))
ROLLBACK
BEGIN
SELECT k + 6, k AS al1 FROM t3 WHERE (s IS NOT NULL) OR (NOT (k + 4 <> -26))
SELECT * FROM t2 WHERE (NOT (c || 's' = 'qgd')) AND (b * 2 <> -32)
DELETE FROM t3 WHERE (k >= k) OR (s > s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -14, 'ggz'), (0, 2, 8, 'a'), (4, 4, 3, 'mn')
SELECT c, b + 5 FROM t2 WHERE NOT (c || 'ba' > 'v')
SELECT id FROM t1 WHERE v < v
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (28, 'y')
INSERT INTO t1 (id, v, name) VALUES (2, NULL, NULL), (38, 23, NULL)
COMMIT
BEGIN
DELETE FROM t3 WHERE ('lr' < 'l') AND (NOT (s <= s))
UPDATE t2 SET n = n + 1
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'uzed'), (22, -13, 'fgc')
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -26, 'apwz'), (5, 4, -7, 'nynk')
SELECT b - 8 AS al0, a / 7 AS al1, c FROM t2
SELECT name FROM t1 WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (26, NULL, 'nwl'), (39, -39, 'nuh')
INSERT INTO t3 (k, s) VALUES (29, NULL), (3, NULL), (13, 'ltbr')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'ali'), (2, 'uhio')
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, NULL, 'err'), (3, 2, NULL, 'dz')
DELETE FROM t2 WHERE b <= 7
INSERT INTO t1 (id, v, name) VALUES (6, 0, 'dkn'), (40, -32, 'nm'), (10, -9, 'qjpxr')
DELETE FROM t3 WHERE k + 7 <> 44
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (35, 31, 'qspc')
DELETE FROM t1 WHERE id + 7 >= 8
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT v + 9 AS al0, v, v FROM t1
COMMIT
SELECT v % -3, name, v FROM t1
BEGIN
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 0, NULL)
SELECT v, v FROM t1 WHERE (name || 'rboo' <> 'qdp') OR ((name IS NULL) OR (v IS NULL))
INSERT INTO t3 (k, s) VALUES (14, 'ogr')
COMMIT
INSERT INTO t3 (k, s) VALUES (2, 'ekvfn'), (24, 'pyj'), (5, 'e')
UPDATE t1 SET name = 'f' WHERE (NOT (v % 2 > 26)) AND ('cmldx' <> 'xlhc')
SELECT * FROM t3 WHERE s <> s
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -39, 'q'), (4, 3, -43, 'vtbo'), (6, 5, NULL, 'q')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t1 WHERE (id + 6 <= 25) AND ((id + 5 < 25) AND (v IS NOT NULL))
SELECT b + 1, n + 1, n + 1 AS al2 FROM t2 WHERE NOT (NOT (c <> 'puyl'))
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, NULL, 'cloyu'), (2, 6, NULL, 'ea'), (4, 2, 16, 'zz')
UPDATE t2 SET n = n + 6 WHERE (NOT ('mqe' || c <> 'jqlqk')) OR ((c <= c) AND ('lpozc' || c > 's'))
DELETE FROM t2 WHERE ((c <= c) AND (c IS NOT NULL)) OR (NOT (n <= -44))
UPDATE t2 SET c = c || 'aej', n = n - 6 WHERE ((n IS NULL) OR (a >= a)) OR (c || 'u' >= 'tybxe')
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 33, 'jtwio'), (4, 3, -34, NULL)
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 46, 'r'), (5, 4, 8, 'y'), (2, 1, 47, NULL)
BEGIN
SELECT * FROM t1 WHERE name || 'xsp' > 'vx'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = 'n'
INSERT INTO t3 (k) VALUES (0), (25), (26)
SELECT -35 FROM t1 WHERE NOT (name >= 'ffsd')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'wvp'), (4, 0, 36, 'lh')
UPDATE t1 SET name = name || 'la'
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (18, 'c'), (15, 'tpokk')
UPDATE t3 SET s = 'amzir'
INSERT INTO t3 (k, s) VALUES (2, 'ti')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'ir'), (2, 5, -43, 'k'), (4, 5, -18, 'a')
UPDATE t1 SET name = name || 'jbo' WHERE v = -44
INSERT INTO t1 (id, v, name) VALUES (0, NULL, 'jgcn')
COMMIT
DROP TABLE IF EXISTS t2
SELECT a / 3 AS al0, 35 FROM t2
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 22, 'qwdu'), (5, 3, -47, 'rpl')
SELECT 3 AS al0, id FROM t1 WHERE name <> name
SELECT * FROM t2
UPDATE t1 SET name = 'm', v = v % 7 WHERE v + 5 < -37
SELECT v % -3 AS al0, id, name FROM t1 WHERE v - 8 > -17
DELETE FROM t3 WHERE (k = k) AND (NOT (k >= k))
INSERT INTO t3 (k) VALUES (18), (11), (12)
UPDATE t2 SET n = -2
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 31, NULL)
DELETE FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, NULL, 'wckw')
INSERT INTO t1 (id, v, name) VALUES (39, -26, 'iclz'), (35, 45, 'bcy'), (31, 24, 'hqhu')
UPDATE t3 SET s = s || 'p' WHERE NOT ((k > k) OR (k <> 4))
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (24, NULL, NULL), (-1, NULL, 'tx')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (20, 'qsgaq'), (30, 'nol'), (30, NULL)
INSERT INTO t3 (k) VALUES (15), (25)
UPDATE t2 SET c = c || 'iuwix'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DROP TABLE t1
UPDATE t3 SET s = 'x' WHERE k + 7 >= -24
INSERT INTO t1 (id, v, name) VALUES (20, 4, 'wy')
UPDATE t1 SET v = v + 2, name = name || 'buz' WHERE v >= v
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -11, 'umpn'), (6, 4, NULL, 'nt'), (3, 2, NULL, 'o')
INSERT INTO t3 (k, s) VALUES (29, 'lof'), (8, 'mdez'), (29, 'mpipa')
SELECT s, k, k - 9 FROM t3 WHERE (('chhg' || s <= 'qcmf') AND (s > s)) AND ((s IS NULL) OR (s > 'dcg'))
UPDATE t2 SET n = -44
SELECT c, a FROM t2 WHERE NOT (NOT (b >= n))
DELETE FROM t3 WHERE NOT (k >= k)
UPDATE t2 SET n = n - 9 WHERE c IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -43, NULL)
INSERT INTO t1 (id, v, name) VALUES (20, -42, 'qogi'), (23, 39, 'mwb'), (-5, -26, 'jbbp')
DELETE FROM t2
SELECT b, a AS al1 FROM t2 WHERE ((c = c) OR (a IS NULL)) AND ((c <> c) AND (n <= a))
UPDATE t2 SET n = 15, c = 'plxd' WHERE c <> c
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT v / -3 FROM t1 WHERE name || 'r' < 'fga'
SELECT k - 2 AS al0 FROM t3
SELECT s, k FROM t3
UPDATE t1 SET v = 45, name = name || 'weoqz'
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 42, 'z')
SELECT v AS al0 FROM t1 WHERE v <= id
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (3, -22, 'knie'), (13, -41, NULL), (28, 30, 'h')
SELECT id, v FROM t1
UPDATE t1 SET v = v + 4, name = name || 'irj' WHERE v = v
DELETE FROM t3 WHERE 'xu' || s <= 'mimo'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 38, 'y'), (1, 0, -30, 'h'), (1, 6, -34, 'kurfs')
UPDATE t2 SET c = 'g', n = n % -3
COMMIT
SELECT * FROM t2
UPDATE t1 SET name = name || 'niv'
INSERT INTO t1 (id, v, name) VALUES (7, -49, 'h')
INSERT INTO t1 (id, v, name) VALUES (19, -9, 'tby'), (12, -45, 'cr')
UPDATE t2 SET n = n + 7, c = 'zz' WHERE NOT (NOT (a >= n))
UPDATE t2 SET n = n % 7
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'fwapt'), (5, 'bc')
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'fhou')
SELECT * FROM t2
UPDATE t1 SET v = v % 3 WHERE v <> v
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v FROM t1 WHERE 'nkqbv' < 'mftfn'
DELETE FROM t3 WHERE (k = k) OR (NOT (s || 'roudc' >= 'mmhno'))
UPDATE t1 SET name = name || 'qwf', v = 45
SELECT id, name, 45 AS al2 FROM t1 WHERE NOT (NOT (name IS NULL))
UPDATE t3 SET s = 'su' WHERE s > s
INSERT INTO t1 (id, v, name) VALUES (3, 47, 'dm')
SELECT b AS al0, a + 3, b + 6 FROM t2
DELETE FROM t3 WHERE s IS NOT NULL
DELETE FROM t1 WHERE NOT ((name >= name) AND (v >= id))
SELECT name FROM t1 WHERE name IS NOT NULL
UPDATE t3 SET s = s || 'tagap' WHERE NOT (NOT (k % 7 > 27))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b + 9 FROM t2 WHERE NOT ((a * 2 > 19) AND (47 >= -6))
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 41, 'elyxt'), (0, 6, 32, 'x')
INSERT INTO t3 (k, s) VALUES (19, 'v')
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -13, 'zvjlk'), (2, 1, -30, 'ni'), (1, 6, 36, 'rdg')
UPDATE t2 SET n = 16, c = c || 'yjzli' WHERE ('x' || c = 'dba') AND ((n % 3 = 19) AND (c || 'dlr' = 'r'))
UPDATE t1 SET name = 'dqc'
UPDATE t3 SET s = 'y'
SELECT s FROM t3 WHERE k = k
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -6, 'gbgtu'), (3, 2, -38, 'c')
SELECT id, name FROM t1 WHERE NOT (NOT (id >= id))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (-3, -45, 'jgfq')
DELETE FROM t3 WHERE NOT (NOT (k IS NULL))
SELECT s, k, k FROM t3 WHERE ((k <= 49) AND ('z' >= 'ata')) OR ('kqkoe' <> 'j')
UPDATE t2 SET c = 'lb', n = n % 7 WHERE c < c
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 24, 'kdwx'), (5, 4, 0, 'wqvnz'), (4, 1, -24, NULL)
UPDATE t2 SET n = n % 7, c = 'y' WHERE c = c
UPDATE t1 SET name = 't' WHERE (NOT (v + 3 < 29)) AND (id + 1 > -13)
INSERT INTO t1 (id, v, name) VALUES (16, 33, NULL)
INSERT INTO t1 (id, v, name) VALUES (40, 1, 'fc')
INSERT INTO t3 (k) VALUES (8), (24)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, 10, 'v')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE ((c <= c) AND (n < a)) AND ((a > 33) AND (c > c))
UPDATE t3 SET s = s || 'hia' WHERE (-4 < 35) AND (NOT (k + 5 >= 36))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t1 (id, v, name) VALUES (-4, 12, 'dx'), (31, -45, 'bsu'), (27, NULL, 'lugst')
SELECT name, id - 3 FROM t1 WHERE ((v <= 33) AND (name IS NULL)) AND (name <> name)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (5, 'vbzn'), (13, 'qo'), (24, 'rlnyg')
SELECT * FROM t2
SELECT k, k FROM t3
ROLLBACK
BEGIN
UPDATE t3 SET s = 'cp'
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -50, 'srakv'), (6, 4, -10, 'cfi')
SELECT k, k FROM t3 WHERE NOT (NOT (s <= s))
UPDATE t3 SET s = 'qrzm' WHERE (NOT (s IS NOT NULL)) AND (('p' || s <= 'yh') AND (k = -7))
INSERT INTO t1 (id, v, name) VALUES (29, 39, 'hq')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT c, -40 AS al1, b % 2 FROM t2
SELECT n / 7, b, c FROM t2 WHERE (a + 3 >= 2) AND ((b >= -14) AND (n > 9))
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 21, 'qrr'), (4, 2, 10, 'yiqv')
DROP TABLE IF EXISTS t2
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 35, 'et'), (1, 1, 45, 'so'), (5, 5, -20, 'd')
DELETE FROM t1 WHERE NOT ((v > -21) AND (v = v))
DELETE FROM t2 WHERE 'jncfb' || c < 'cy'
SELECT v, v, name FROM t1 WHERE NOT ((name IS NOT NULL) OR (v <= id))
UPDATE t2 SET c = 'tqago' WHERE ((b >= -42) AND (a > 41)) OR ((b >= 50) AND (c <> 'qln'))
INSERT INTO t1 (id, v, name) VALUES (4, -17, 'c')
INSERT INTO t1 (id, v, name) VALUES (34, 43, 'c'), (23, -1, NULL)
DELETE FROM t2
DELETE FROM t1 WHERE ((name = 'tzbd') OR (id < v)) OR (name || 'aqhgq' <> 'b')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DROP TABLE IF EXISTS t3
COMMIT
BEGIN
UPDATE t3 SET s = 'aa'
UPDATE t2 SET c = c || 'kfyjc', n = n - 5
SELECT * FROM t3 WHERE (s <= s) OR ((s > s) OR (k % 2 <= 19))
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 13, 'duuxu'), (2, 5, 36, 'dizbq')
SELECT n + 9 AS al0 FROM t2 WHERE b % 3 = 29
SELECT a, b FROM t2 WHERE 'fbo' > 'dmryt'
COMMIT
INSERT INTO t3 (k, s) VALUES (21, 'h')
UPDATE t3 SET s = 'rsxno'
SELECT * FROM t3 WHERE k - 6 > -48
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
BEGIN
DELETE FROM t1 WHERE (NOT (name IS NOT NULL)) OR ((name <= name) OR (name <> 'ef'))
DELETE FROM t2 WHERE b <> n
UPDATE t3 SET s = 'iplt'
UPDATE t1 SET v = v % 2, name = name || 'd' WHERE id = 26
SELECT b, c, a FROM t2 WHERE 'j' || c < 'qxoie'
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'sj'), (0, NULL, 'vus')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (20, 'es'), (15, 'uzz')
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -7, 'lid')
COMMIT
BEGIN
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (28), (0)
SELECT name, v + 6 AS al1, id AS al2 FROM t1
INSERT INTO t3 (k, s) VALUES (10, 'c'), (14, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 4, 'ik'), (4, 4, 27, NULL)
DELETE FROM t1 WHERE ((name >= 'te') AND (v > 14)) OR (name <= name)
SELECT c FROM t2
DELETE FROM t3
SELECT name, v + 5 FROM t1 WHERE name IS NULL
INSERT INTO t1 (id, v, name) VALUES (28, 27, 'q')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v + 9, name = 'a' WHERE ((v >= -37) OR ('ofr' || name > 'ibjz')) AND (id > 8)
SELECT k - 9 AS al0, k + 9 FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 0, 'ikjz')
SELECT id, name, id FROM t1 WHERE NOT (v < -28)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -4, 'hv'), (2, 2, NULL, 'xj')
UPDATE t2 SET n = n - 2, c = c || 'dp'
UPDATE t1 SET name = name || 'km'
SELECT -37 FROM t3 WHERE s >= s
SELECT b, n + 3 AS al1 FROM t2 WHERE NOT ((b < 39) AND (c IS NULL))
UPDATE t3 SET s = s || 'njwlo' WHERE NOT (k <= -35)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (1, 9, 'ix')
UPDATE t3 SET s = s || 'mwdee' WHERE s < s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v + 8, name = 'gu' WHERE id >= -8
SELECT c, b + 9 FROM t2 WHERE c <= c
SELECT id AS al0, name FROM t1 WHERE (NOT (name < name)) AND (NOT (name IS NULL))
SELECT b % 3, n, c FROM t2 WHERE a <= a
UPDATE t3 SET s = s || 'kkglf' WHERE k > k
SELECT * FROM t2 WHERE b IS NULL
DELETE FROM t1 WHERE (name || 'ffwww' >= 'zgqo') OR (v IS NULL)
UPDATE t1 SET v = v + 5
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 6, 'g'), (4, 2, 25, 'pp'), (3, 4, NULL, 'vu')
SELECT name, id + 9 FROM t1 WHERE (id + 2 <> 28) AND ((id % 7 <= 4) OR (-13 >= 45))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'g' WHERE s IS NULL
SELECT * FROM t2 WHERE ((c <> c) AND (34 <> 34)) AND (c || 'peg' < 'ihk')
SELECT * FROM t2 WHERE (NOT (n = a)) AND ((n % 7 < 19) OR (n <= 43))
INSERT INTO t3 (k, s) VALUES (9, 'tc'), (3, 'a'), (0, 'awgez')
SELECT k AS al0, k % 3 AS al1 FROM t3 WHERE k <> -21
INSERT INTO t3 (k, s) VALUES (9, 'a')
UPDATE t2 SET c = c || 'vhex' WHERE (a <= a) AND (c IS NOT NULL)
SELECT k % 3 AS al0, -18 AS al1, k FROM t3
SELECT id FROM t1 WHERE v >= id
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (17, 'xl'), (26, 'sym'), (12, NULL)
INSERT INTO t3 (k, s) VALUES (16, 'ncpnf')
SELECT 34 AS al0, id FROM t1
SELECT a AS al0, b FROM t2 WHERE b * 2 < 41
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -19, 'hgup')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, 33, 'xu')
SELECT k, k / 3 AS al1, s FROM t3 WHERE k * 3 > -42
UPDATE t1 SET name = name || 'fbrd' WHERE (name || 'vfbm' > 'm') AND ('bhepv' || name > 'jufze')
INSERT INTO t3 (k, s) VALUES (14, 's')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT v AS al0, v, v / 7 AS al2 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -26, 'd')
INSERT INTO t1 (id, v, name) VALUES (36, NULL, NULL)
INSERT INTO t1 (id, v, name) VALUES (-5, 14, 'pyh'), (37, 50, 'v')
SELECT b, a FROM t2 WHERE (b <= a) AND (c <> c)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (24, NULL), (21, 'cxy')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -7, 'e')
INSERT INTO t1 (id, v, name) VALUES (40, 11, 't'), (9, 48, 'caikc')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k FROM t3
SELECT n, n, a FROM t2
SELECT k FROM t3
SELECT b, b FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v % 2 WHERE NOT (v IS NOT NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'xe', n = n + 1 WHERE n < -8
UPDATE t2 SET n = n - 9, c = 'icz' WHERE ((c > c) OR (c IS NOT NULL)) OR (NOT (a IS NULL))
UPDATE t1 SET name = name || 'z' WHERE ((name || 'lija' <> 'nuw') AND (0 >= -47)) OR ('jx' = 'uw')
DELETE FROM t3 WHERE k = 16
INSERT INTO t3 (k, s) VALUES (23, 'atja')
COMMIT
BEGIN
SELECT c, n / 3 AS al1, a FROM t2 WHERE 22 <> 41
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, NULL, NULL), (2, -38, 'ei')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 26, 'urp'), (4, 3, -28, NULL), (6, 0, 20, 'dtmfk')
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'pzlw'), (-3, -44, 'r')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 31, 'li'), (6, 0, -12, 'ob'), (1, 0, 22, 'neq')
DELETE FROM t3 WHERE (29 < -29) OR (k >= k)
SELECT k % 7, -45, k AS al2 FROM t3 WHERE (NOT (k >= 0)) OR (s <> 'ri')
SELECT v, name, v + 8 FROM t1
INSERT INTO t1 (id, v, name) VALUES (35, -38, 'sxe')
COMMIT
UPDATE t2 SET n = n % -3 WHERE NOT (NOT (a >= a))
DELETE FROM t3 WHERE ((k > k) OR (k <> 31)) OR (NOT (s IS NOT NULL))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE s IS NOT NULL
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (30, -27, 'de'), (4, -7, 'jm'), (18, -2, 'zv')
DELETE FROM t2 WHERE NOT ((c > c) AND (c <= c))
UPDATE t2 SET n = 9
SELECT name, v + 7 AS al1, name FROM t1 WHERE (id <= 11) AND ((v < id) OR (id = v))
SELECT s, k, k + 6 AS al2 FROM t3 WHERE k < k
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'm'), (38, 36, 'oax'), (20, -37, 'fkwha')
DELETE FROM t3 WHERE ((s < s) AND (k * 2 >= -27)) AND (k >= 1)
SELECT k + 6 AS al0 FROM t3
INSERT INTO t3 (k, s) VALUES (30, 'xcjl'), (29, 'tr')
ROLLBACK
UPDATE t1 SET v = v + 2, name = 'ch' WHERE ((id = v) OR (name IS NOT NULL)) OR (id >= v)
BEGIN
UPDATE t3 SET s = s || 'ctvlx' WHERE 'iostp' > 'vzjyq'
SELECT k / 3, s, k FROM t3 WHERE 'h' < 'd'
SELECT s, k FROM t3 WHERE s IS NOT NULL
UPDATE t2 SET n = n - 4, c = c || 'im'
SELECT s FROM t3 WHERE s <= s
COMMIT
BEGIN
UPDATE t2 SET c = c || 'ijewn', n = n - 4 WHERE c > 'spygn'
UPDATE t2 SET c = 'xh', n = n - 4 WHERE (b <= -45) OR ((c <= c) OR (c <> c))
SELECT a, a + 9 AS al1 FROM t2
SELECT v, id, v FROM t1
SELECT k FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
UPDATE t3 SET s = 'dvzar' WHERE s IS NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT a AS al0, a, a AS al2 FROM t2 WHERE (-16 < 6) OR ('oamiq' || c = 'a')
INSERT INTO t3 (k, s) VALUES (0, 'wdgvy'), (25, 'ridak'), (2, 'j')
SELECT * FROM t2 WHERE (b * 3 > 46) AND (b IS NOT NULL)
COMMIT
BEGIN
SELECT * FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -19, 'ni'), (1, 0, -41, 'v'), (4, 6, 13, 'q')
SELECT v + 3, id AS al1 FROM t1 WHERE ((id + 6 <= 35) AND (-16 >= 47)) AND (NOT (name >= name))
SELECT k FROM t3
UPDATE t1 SET v = v + 4
COMMIT
BEGIN
DELETE FROM t1 WHERE ((v + 1 <> -1) OR (v - 6 <= -14)) AND (name > name)
UPDATE t3 SET s = s || 'rh' WHERE s IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (20, 33, 'mj')
UPDATE t1 SET name = NULL, v = v % 3
COMMIT
DELETE FROM t3 WHERE (NOT (k * 2 = -26)) OR ((k <= k) OR ('pmye' > 'dxvh'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE NOT ((s <= s) AND (s < s))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 28, 'wlsyu')
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'g')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'hm', v = v - 2
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 37, 'tc'), (1, 6, -32, 'luwd'), (2, 1, -11, 'kk')
INSERT INTO t3 (k, s) VALUES (25, 'pngu'), (16, NULL)
SELECT id FROM t1 WHERE name <> 'mnn'
UPDATE t3 SET s = 'ygga' WHERE NOT ('x' || s < 'ds')
COMMIT
BEGIN
SELECT id FROM t1
SELECT n AS al0, n, a FROM t2 WHERE ((c < c) OR (a >= b)) AND ((a * 2 <= -49) OR ('o' || c = 'i'))
UPDATE t1 SET v = -9, name = 'hqsn' WHERE (id IS NOT NULL) AND ((v < v) OR ('ahyf' = 'bgqb'))
INSERT INTO t3 (k, s) VALUES (20, NULL), (1, 'uwc')
UPDATE t1 SET v = -35, name = name || 'at' WHERE (name <= name) OR ((name <> 'qt') OR (id >= 22))
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, NULL, 'ooao'), (3, 6, -22, NULL)
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'tkgd'), (10, 36, NULL)
SELECT id - 7 AS al0, id, name FROM t1 WHERE (NOT (v <> id)) OR ('knhe' || name > 'ttkof')
SELECT id, v AS al1, v - 1 AS al2 FROM t1 WHERE NOT (v = v)
SELECT k FROM t3 WHERE s || 'szzsy' > 'tfqju'
COMMIT
BEGIN
SELECT k + 2, k / -3, k + 3 AS al2 FROM t3 WHERE s <> 'qit'
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -36, 'iva'), (4, 0, NULL, 'hia'), (3, 0, 6, 'jnc')
INSERT INTO t1 (id, v, name) VALUES (19, -18, NULL), (7, 25, 'tq')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (28, -31, 'q')
SELECT id / 3 AS al0 FROM t1
DELETE FROM t2 WHERE a * 2 <> 45
COMMIT
SELECT name FROM t1 WHERE name <> name
BEGIN
SELECT * FROM t2 WHERE c <= c
DELETE FROM t3
SELECT 8 AS al0, k FROM t3 WHERE (NOT (s IS NULL)) AND (NOT (s <> s))
SELECT k - 8, s FROM t3 WHERE NOT ((k <= k) AND ('x' = 'vho'))
UPDATE t3 SET s = s || 'yff' WHERE k <= 38
INSERT INTO t1 (id, v, name) VALUES (20, 4, 'aa'), (9, 40, 'jfqm')
ROLLBACK
SELECT c, a / 3 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = s || 'd'
UPDATE t1 SET v = v + 3 WHERE id IS NULL
SELECT name, name FROM t1 WHERE (name IS NOT NULL) OR (v < -37)
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -41, 'llozf')
UPDATE t1 SET v = v + 1
INSERT INTO t3 (k, s) VALUES (22, 'tw')
INSERT INTO t3 (k, s) VALUES (9, 'nvfi'), (17, NULL), (8, 'sm')
DROP TABLE t2
SELECT * FROM t2 WHERE ((c <= 'ph') OR (n + 9 <= -21)) AND (NOT (n = a))
SELECT * FROM t1 WHERE (name IS NOT NULL) AND (NOT (v <> v))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -16, 'wb')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'r' WHERE (NOT ('pzlxo' >= 'cfe')) OR (NOT (s > s))
INSERT INTO t1 (id, v, name) VALUES (36, -8, 'dtew'), (13, 34, 'msgo')
INSERT INTO t3 (k, s) VALUES (8, 'fzltp'), (1, NULL), (21, 'yf')
ROLLBACK
DELETE FROM t2
BEGIN
SELECT * FROM t2 WHERE (a < a) AND ((a < 11) OR ('m' || c > 'k'))
UPDATE t2 SET n = n % 3 WHERE c || 'ge' >= 'j'
INSERT INTO t3 (k, s) VALUES (9, NULL), (21, 'jku')
COMMIT
SELECT b AS al0 FROM t2
SELECT v, id FROM t1 WHERE (id = v) OR ((v * 2 <> -11) AND (name || 'j' <> 'mpq'))
DELETE FROM t3
DROP TABLE IF EXISTS t1
BEGIN
SELECT * FROM t3 WHERE ((s <= s) OR (s <= 'qrb')) OR (k % -3 = 29)
SELECT id % 7, name, id FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -30, 'noz'), (3, 3, -45, 'lnub'), (1, 4, -22, 'mrvgz')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'bi'), (6, 6, 20, 'ccve')
INSERT INTO t1 (id, v, name) VALUES (32, 42, 'kw')
INSERT INTO t3 (k, s) VALUES (5, NULL)
SELECT s FROM t3 WHERE k IS NULL
COMMIT
SELECT k + 1 AS al0 FROM t3 WHERE ((s <> s) OR (s <> 'm')) AND ((k * 2 < -28) OR (s <= s))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -21, 'p'), (1, 0, -39, 'h')
INSERT INTO t3 (k, s) VALUES (13, 'oyysb'), (7, 'bmh')
SELECT 48, k FROM t3 WHERE s <> s
DELETE FROM t2 WHERE c = 'cyjr'
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 14, 'qbzx'), (4, 6, -12, 'oddi')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 29, 'zvjfw')
SELECT * FROM t2 WHERE NOT ((c IS NOT NULL) AND (b <> 10))
UPDATE t2 SET n = 18, c = c || 'vgn' WHERE b <= n
UPDATE t1 SET v = v - 7 WHERE NOT (name || 'hxld' = 'vquz')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -24, 'fz')
INSERT INTO t1 (id, v, name) VALUES (35, 50, 'u'), (8, 48, 'd'), (33, 48, 'ttoax')
DELETE FROM t1 WHERE (NOT (name > name)) OR (NOT (id > 40))
INSERT INTO t1 (id, v, name) VALUES (34, -4, 'pr')
SELECT v % 7, id + 2 AS al1 FROM t1 WHERE NOT (v + 2 < 40)
DELETE FROM t2 WHERE a <> a
SELECT k, k, k AS al2 FROM t3 WHERE NOT (NOT (k + 1 = -14))
COMMIT
BEGIN
UPDATE t2 SET c = 'sdlpn' WHERE NOT (NOT ('bokww' || c >= 'dpyw'))
DELETE FROM t3 WHERE NOT (k < k)
UPDATE t1 SET name = 'ulg', v = v + 7 WHERE (id <= -9) OR (NOT (v >= 48))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 0, 'cc'), (1, 4, 12, NULL)
INSERT INTO t1 (id, v, name) VALUES (31, -39, 'wpus')
INSERT INTO t3 (k) VALUES (0), (27), (6)
UPDATE t1 SET name = 'wu', v = -48 WHERE NOT (id > v)
SELECT * FROM t3 WHERE k > k
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 40, 'gj'), (4, 2, -7, 'jruzh')
INSERT INTO t1 (id, v, name) VALUES (16, 45, 'tqyo'), (25, -40, 'scjb'), (4, -10, NULL)
UPDATE t3 SET s = s || 'ee' WHERE ('r' = 'nerc') OR ((k <= k) OR (k = k))
SELECT k AS al0, k - 4 AS al1 FROM t3 WHERE ((k + 4 > 14) AND ('btpmw' || s <= 'hgjom')) OR (k >= k)
DELETE FROM t2 WHERE c < c
UPDATE t1 SET v = v - 9 WHERE ((v IS NOT NULL) OR (v % -3 < 35)) OR (NOT ('ec' <= 'eeoj'))
SELECT a FROM t2 WHERE (c < 'bkek') AND ((b % 7 < -7) AND (n % 7 >= -44))
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'tcrn'), (2, 3, 32, 'lpavt')
SELECT name, id FROM t1 WHERE name <= name
DELETE FROM t2 WHERE n <= -25
ROLLBACK
DELETE FROM t2 WHERE b <> -40
BEGIN
SELECT c FROM t2 WHERE (NOT ('qzkbb' || c <= 'ozke')) AND (NOT (a % 3 = -16))
SELECT v - 6 FROM t1
INSERT INTO t1 (id, v, name) VALUES (3, -11, 'hz'), (27, -29, 'dsap'), (7, 34, 't')
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (30, NULL, 'n')
UPDATE t2 SET c = c || 'enu' WHERE ((c <= c) OR ('ww' || c >= 'sltpo')) AND (NOT (a < a))
COMMIT
SELECT * FROM t3 WHERE 28 = -26
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'vpqf', v = v - 2 WHERE NOT ((name <= name) OR (id <> id))
INSERT INTO t1 (id, v, name) VALUES (30, -17, NULL)
SELECT * FROM t2 WHERE 6 < 19
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 17, 'pdfi')
COMMIT
UPDATE t3 SET s = s || 'i' WHERE ((k < 11) OR (s || 'im' > 'aw')) OR (k + 1 <= -31)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, 19, NULL), (15, -8, 'f')
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 9, 'f')
UPDATE t3 SET s = s || 'hz'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t1 WHERE ((id = v) AND (-49 >= 1)) OR ((v IS NOT NULL) AND (v > id))
INSERT INTO t1 (id, v, name) VALUES (12, 41, 'tutq'), (17, NULL, 'k')
SELECT k % -3 AS al0 FROM t3 WHERE ((k IS NULL) OR (k <> 30)) AND (s IS NULL)
UPDATE t2 SET c = 'um'
DELETE FROM t3 WHERE k - 9 > 30
SELECT c, a, b - 2 FROM t2 WHERE b = 6
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -6, 'naspv')
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -14, 'ri'), (0, 4, 2, 'aadf')
INSERT INTO t1 (id, v, name) VALUES (-4, 0, 'swvo')
UPDATE t2 SET c = 'xp', n = -6
UPDATE t3 SET s = s || 'hox'
COMMIT
SELECT k AS al0, k FROM t3 WHERE (NOT (k > k)) OR ((k IS NOT NULL) OR (s < s))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = name || 'pozx', v = v - 6
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 16, NULL), (1, 3, -32, 'bhejp'), (0, 2, 31, 'i')
SELECT id AS al0, -46 AS al1 FROM t1 WHERE v <> id
DELETE FROM t2 WHERE (n < -29) AND (NOT (n - 2 < 30))
SELECT a, n + 1 AS al1, a FROM t2 WHERE NOT (n - 6 >= -8)
INSERT INTO t1 (id, v, name) VALUES (18, -16, 'k'), (-1, -20, 'wr')
SELECT a FROM t2 WHERE (NOT (b IS NOT NULL)) OR ((b <> a) AND (a <= -43))
COMMIT
DROP TABLE IF EXISTS t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -31, 'ypqjy')
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 50, 'fg'), (1, 5, -7, NULL)
INSERT INTO t3 (k, s) VALUES (5, 'emyuq'), (29, 's')
INSERT INTO t1 (id, v, name) VALUES (35, 34, 'i'), (38, 48, 'd')
UPDATE t1 SET name = 'hmomj'
COMMIT
DELETE FROM t2 WHERE (n IS NULL) AND ((a + 3 <> -34) AND (c = 'frwx'))
BEGIN
UPDATE t2 SET c = c || 'w' WHERE NOT ((a >= n) AND (n + 1 >= -50))
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 45, 'tzt'), (5, 6, -32, 'zzyjs')
UPDATE t1 SET v = v - 6 WHERE id >= v
SELECT * FROM t1 WHERE v <> 21
SELECT * FROM t1
SELECT id FROM t1 WHERE 'hdvsg' > 'agdo'
UPDATE t2 SET c = 'ely' WHERE b <> -34
INSERT INTO t3 (k, s) VALUES (30, 'ahzhh'), (25, 'xuvn'), (29, NULL)
SELECT * FROM t3 WHERE ((s || 'x' >= 'g') OR (k < 39)) AND ((k <> k) OR (s <> s))
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 12, 'feef'), (6, 2, -13, 'rh')
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -11, 'ldg'), (3, 4, -45, 'oe')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (20, NULL), (11, 's')
DELETE FROM t1
UPDATE t2 SET n = 41
UPDATE t3 SET s = 'jeii'
UPDATE t1 SET v = v + 8
SELECT id, id AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -31, 'ueg')
UPDATE t1 SET v = v + 9 WHERE (v > 4) AND ((v > id) AND (name < name))
INSERT INTO t3 (k) VALUES (25), (26)
UPDATE t3 SET s = s || 'wqhk' WHERE k = -23
INSERT INTO t1 (id, v, name) VALUES (25, NULL, NULL)
UPDATE t1 SET v = v % 3 WHERE NOT (NOT (v = v))
COMMIT
SELECT * FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (22, 'uc')
DELETE FROM t3 WHERE NOT (k * 2 < -26)
UPDATE t3 SET s = 'h'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT n, a, b % 2 AS al2 FROM t2 WHERE c IS NOT NULL
UPDATE t3 SET s = s || 'ndht'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, c, b FROM t2 WHERE ((b * 3 <> -11) AND (c >= c)) AND ((c IS NULL) AND (a >= n))
SELECT * FROM t2 WHERE b - 8 <> 0
UPDATE t2 SET n = n + 3, c = 'gy' WHERE c <= c
INSERT INTO t3 (k) VALUES (11), (30), (11)
DELETE FROM t2
COMMIT
BEGIN
SELECT * FROM t3
SELECT * FROM t2 WHERE a IS NULL
SELECT * FROM t2
COMMIT
BEGIN
DELETE FROM t1
UPDATE t3 SET s = 'kswtk'
UPDATE t3 SET s = 'nzk' WHERE (('kw' || s > 'ko') OR (s >= 'bjya')) AND (s <> 'jtb')
INSERT INTO t3 (k, s) VALUES (8, 'fj'), (23, 'j'), (3, 'zojy')
INSERT INTO t3 (k, s) VALUES (3, 'zfljy'), (3, 'biww')
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DROP TABLE IF EXISTS t3
DELETE FROM t3 WHERE k < k
SELECT id - 3 AS al0, v + 8 FROM t1 WHERE ((v <= 40) AND (id + 7 = -12)) AND ((name = name) OR (v < v))
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -31, 'qnvd')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (12)
INSERT INTO t1 (id, v, name) VALUES (23, 47, 'y'), (9, NULL, 'e')
UPDATE t3 SET s = s || 'rozws' WHERE NOT (k - 9 >= -47)
SELECT v AS al0, id, name FROM t1
SELECT b + 9 AS al0, a, b AS al2 FROM t2 WHERE (a > b) AND (c IS NOT NULL)
SELECT k, s, s FROM t3 WHERE (s = s) OR (NOT (k IS NOT NULL))
DROP TABLE IF EXISTS t2
SELECT * FROM t3 WHERE k > k
UPDATE t2 SET c = c || 'dz', n = 19 WHERE NOT (NOT (b <> n))
INSERT INTO t1 (id, v, name) VALUES (30, 34, 'stp'), (38, 14, NULL)
UPDATE t3 SET s = 'vhjt'
COMMIT
UPDATE t3 SET s = s || 'x' WHERE ((s || 'i' <> 'dlns') AND (k >= k)) AND (NOT (k <= -42))
BEGIN
SELECT * FROM t3 WHERE ((k < -27) OR (k = -49)) OR ((k <= -12) OR (s <= s))
SELECT name, name FROM t1 WHERE (NOT (v <> v)) AND (v < v)
SELECT id + 6 AS al0, id FROM t1 WHERE (id >= v) AND (id = 12)
UPDATE t2 SET c = 'ktnbr', n = n + 1 WHERE (a + 9 <> -45) OR (NOT (n IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (5, NULL), (30, 'jge')
SELECT * FROM t1 WHERE (v <= -2) OR ((-38 <> -28) AND (v IS NULL))
INSERT INTO t1 (id, v, name) VALUES (-1, -23, 'dlo'), (21, 10, 'hheh')
DELETE FROM t1 WHERE -2 < -14
UPDATE t3 SET s = 'krhmg' WHERE s IS NULL
UPDATE t1 SET v = v % 3, name = 'dg'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -4, 'vjvi')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (0, 'iy')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -3, 'xpz'), (3, 5, 33, 'l'), (0, 2, 39, NULL)
SELECT * FROM t1 WHERE NOT ('yit' <= 'b')
COMMIT
SELECT s, k + 1 FROM t3
INSERT INTO t1 (id, v, name) VALUES (27, 18, 'puu')
SELECT name, v % -3 AS al1 FROM t1
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'ylwh')
BEGIN
SELECT n AS al0 FROM t2 WHERE c IS NULL
UPDATE t2 SET c = c || 'gcpyz', n = n - 7 WHERE (a >= n) AND (a - 7 > 5)
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (4, -26, 'apkyi')
BEGIN
SELECT * FROM t2 WHERE NOT (NOT (c > c))
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (30, 10, NULL)
UPDATE t2 SET c = c || 'l', n = 16
BEGIN
DELETE FROM t2 WHERE b = 7
COMMIT
SELECT s, k AS al1 FROM t3 WHERE ((k IS NOT NULL) AND (k <> -20)) AND (('tia' = 'y') AND (k IS NULL))
BEGIN
SELECT v, v, v % 7 AS al2 FROM t1 WHERE name IS NOT NULL
DROP TABLE t1
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 47, NULL)
COMMIT
BEGIN
SELECT k, k, k + 1 FROM t3 WHERE NOT ((-21 >= 40) OR (s IS NULL))
DELETE FROM t3 WHERE (NOT (k > k)) AND (s = s)
SELECT n / -3 FROM t2 WHERE (NOT (c IS NULL)) OR (c IS NULL)
SELECT k, k % 2 AS al1, k % 7 AS al2 FROM t3 WHERE k - 7 >= -20
SELECT * FROM t2 WHERE NOT ((c IS NOT NULL) OR ('jj' <= 'j'))
SELECT * FROM t1 WHERE NOT ((v + 6 = -3) OR (id = v))
DELETE FROM t2 WHERE n < b
UPDATE t3 SET s = s || 'yezf' WHERE k <= -50
UPDATE t1 SET name = name || 'elcyf'
UPDATE t3 SET s = 'xde' WHERE NOT ((k IS NULL) AND (k * 3 >= 29))
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'r'), (0, 3, -25, 'lcl'), (1, 2, -47, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 11, 'msu'), (4, 5, 16, 'ed'), (2, 2, -43, 't')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (13, -16, 'hxz')
UPDATE t3 SET s = s || 'xgkj'
UPDATE t3 SET s = 'fja'
UPDATE t1 SET v = 27, name = name || 'lsl' WHERE ((id < id) OR (v + 9 > 30)) AND (v <= -29)
UPDATE t2 SET n = n - 6 WHERE (n * 3 >= 28) AND ((c IS NOT NULL) AND ('rx' || c >= 'lf'))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -38, NULL), (0, 1, 36, 'hv'), (1, 0, 18, 'gjsxn')
SELECT 18, k AS al1 FROM t3 WHERE s >= s
INSERT INTO t1 (id, v, name) VALUES (19, -50, 'l'), (34, 5, 'u')
UPDATE t1 SET name = name || 'th' WHERE NOT (name > name)
DROP TABLE t2
ROLLBACK
BEGIN
UPDATE t2 SET c = c || 'dqbc', n = n - 3
COMMIT
BEGIN
SELECT * FROM t1 WHERE v <= -8
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -40, NULL)
UPDATE t1 SET v = 16, name = name || 'wj'
INSERT INTO t1 (id, v, name) VALUES (4, 48, 'q')
SELECT s FROM t3 WHERE k >= k
SELECT v + 2 AS al0, v, id FROM t1 WHERE (id > id) AND (v % 3 < -37)
INSERT INTO t1 (id, v, name) VALUES (29, 11, 'r')
INSERT INTO t1 (id, v, name) VALUES (-2, -30, 'hjc')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (13, 'ptgdh'), (5, 'a')
INSERT INTO t3 (k, s) VALUES (7, 't'), (5, 'itvt'), (13, 'uz')
SELECT b + 9 AS al0 FROM t2 WHERE n <= b
SELECT k, k FROM t3 WHERE s < 'nr'
DELETE FROM t3 WHERE ((k IS NULL) OR (k + 5 <> 28)) AND (k + 6 > -32)
SELECT * FROM t2 WHERE c = c
INSERT INTO t1 (id, v, name) VALUES (16, NULL, 'cbott'), (9, -36, 'ufp')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 19, 'm'), (3, 6, -45, 'jqjq')
SELECT * FROM t3 WHERE ((k > k) OR (k IS NULL)) AND (NOT ('oy' >= 'b'))
COMMIT
BEGIN
SELECT * FROM t2 WHERE NOT (NOT (c <= c))
SELECT * FROM t2 WHERE ((b + 5 >= -11) OR (n >= n)) OR ((n + 7 < -36) AND (n >= -24))
INSERT INTO t3 (k) VALUES (13), (0)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k) VALUES (26), (9)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 20, 'egir'), (0, 0, NULL, 'oihaq')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -14, 'gxjr')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (8, 34, 'naick'), (39, -40, NULL)
