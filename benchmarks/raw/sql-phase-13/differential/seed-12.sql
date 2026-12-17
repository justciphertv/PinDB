CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
UPDATE t2 SET c = 'dowk' WHERE (NOT (c >= c)) OR (NOT (b <> n))
INSERT INTO t1 (id, v, name) VALUES (9, 27, 's'), (3, 13, 'zv'), (22, 46, 'wz')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -10, 'odd'), (3, 5, -13, 'etzex'), (2, 3, -39, NULL)
SELECT k % 3 AS al0 FROM t3 WHERE NOT (k - 5 < 49)
UPDATE t2 SET n = -7, c = 'wlfnx'
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -28, NULL), (3, 1, 50, NULL), (2, 0, -36, NULL)
UPDATE t2 SET c = c || 'lxiei'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'r' WHERE k * 2 <= 46
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 7, 'wzjcr')
SELECT k - 6, k FROM t3
UPDATE t3 SET s = s || 'dd' WHERE NOT ((k > k) AND (k < 39))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, -34, NULL), (8, 8, 'g')
SELECT b % 2, a % 3 AS al1, c FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t1 SET v = -13
SELECT c, n, n / 3 FROM t2 WHERE ((c > c) OR (n >= n)) AND ((c IS NULL) OR (b < -24))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t2
COMMIT
BEGIN
SELECT id AS al0, v / 7 FROM t1 WHERE (id > 37) AND (NOT (id IS NULL))
SELECT id / 3 AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (40, 6, 'rmni')
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 28, 'oogf'), (0, 4, -48, NULL)
DELETE FROM t2 WHERE c = c
DELETE FROM t2 WHERE a <= -2
UPDATE t3 SET s = s || 'u' WHERE s < s
DELETE FROM t2 WHERE c <= c
INSERT INTO t3 (k, s) VALUES (25, 't')
COMMIT
BEGIN
UPDATE t2 SET c = c || 'pox', n = -14 WHERE NOT ((a = 6) AND (n * 2 <> 1))
SELECT c FROM t2 WHERE NOT (NOT (b < 12))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (20, -8, 'jfkd'), (-2, -12, 'oge'), (10, 15, 'l')
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE ((k >= k) AND ('by' || s = 'yzqa')) AND ((k + 7 <> 42) AND (k % 3 >= -42))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'ombxt'), (0, 3, -18, 's'), (4, 2, -11, NULL)
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'nhta'), (20, -40, 'iydfo'), (31, NULL, NULL)
UPDATE t1 SET v = v + 1 WHERE id + 1 < 12
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (14), (12)
SELECT s, k, s FROM t3
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'l'
DELETE FROM t2 WHERE NOT (c <= c)
DELETE FROM t1 WHERE id = v
DELETE FROM t1 WHERE ((name || 'u' = 'hoamt') OR ('as' || name >= 'kwg')) OR (name >= name)
UPDATE t2 SET c = c || 'domn', n = n - 9
INSERT INTO t3 (k, s) VALUES (23, 'vpdw')
UPDATE t1 SET v = v - 9, name = 'pnxxo' WHERE ((name <= name) OR (id IS NULL)) OR ((24 = 11) AND (id >= -24))
INSERT INTO t3 (k) VALUES (29), (14), (16)
DELETE FROM t2 WHERE -36 <> 5
UPDATE t3 SET s = 'pmtk'
SELECT s FROM t3
INSERT INTO t3 (k, s) VALUES (4, 'gun'), (17, 'gs'), (16, 'tod')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v FROM t1 WHERE name <> name
SELECT * FROM t1 WHERE (id > 48) OR (name IS NULL)
SELECT * FROM t2 WHERE c > c
DELETE FROM t1 WHERE name < name
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -26, 'fkwe')
UPDATE t3 SET s = 'tz' WHERE (s <= s) OR ((s < s) OR (s IS NULL))
INSERT INTO t1 (id, v, name) VALUES (14, 19, 'zo')
DROP TABLE IF EXISTS t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (37, -6, 'egpw'), (27, NULL, 'o'), (7, -42, 'yy')
INSERT INTO t3 (k, s) VALUES (24, 'uxojt'), (6, 'j'), (20, 'pvhb')
INSERT INTO t1 (id, v, name) VALUES (39, 42, 'w'), (15, 0, 'd'), (22, -9, NULL)
SELECT id, id AS al1, v FROM t1
SELECT * FROM t2 WHERE 'vil' || c < 'l'
SELECT name FROM t1 WHERE ((name <= name) AND (id = id)) OR (NOT (name > name))
DELETE FROM t1 WHERE ((name IS NULL) AND (v >= id)) AND (v <> id)
SELECT k / 3 AS al0, s, k FROM t3
SELECT c FROM t2 WHERE c >= 'o'
UPDATE t3 SET s = 'xhnj'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT -8 FROM t2 WHERE b + 2 < -27
INSERT INTO t1 (id, v, name) VALUES (21, 47, NULL)
SELECT name FROM t1 WHERE v >= v
UPDATE t2 SET n = n + 5 WHERE (c || 'sul' >= 'j') OR (c IS NULL)
UPDATE t2 SET c = c || 'geqpg' WHERE ((c || 'pi' > 'onrys') AND (c < 'dytu')) AND (NOT (a = n))
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'dg'), (15, 14, 'ygjo')
SELECT b, n FROM t2 WHERE (NOT (n <> n)) OR ((c = c) AND (n <> a))
UPDATE t3 SET s = 'ae' WHERE (s = s) AND (NOT (s <> s))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a - 2, b - 4 AS al1, n / 3 AS al2 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'rfi' WHERE s = s
SELECT * FROM t3 WHERE k <> -22
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 37, 'mddor'), (6, 2, -45, 's'), (5, 3, 2, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (6, 'fa')
SELECT k % 7 AS al0 FROM t3 WHERE NOT ((k - 9 <> 36) AND (40 = -22))
SELECT -42 AS al0, s FROM t3 WHERE s < 'kexxq'
DELETE FROM t1 WHERE name <= name
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 13, 'i'), (5, 0, 4, 'fok')
SELECT * FROM t3 WHERE k = k
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (29, 'oz'), (18, 'qcu'), (24, 'bktpm')
UPDATE t1 SET name = name || 'ofxw' WHERE NOT (v < 16)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t2 WHERE c IS NULL
UPDATE t1 SET name = 'k'
INSERT INTO t3 (k, s) VALUES (10, NULL), (14, 'bj'), (16, 'dusaw')
UPDATE t2 SET c = 'tc' WHERE a > a
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'cvxxw'), (11, 'bfld')
UPDATE t1 SET v = v % 2, name = name || 'xnfc' WHERE (NOT (id > v)) AND (v < id)
SELECT n / 2 AS al0, a - 5 AS al1, b % -3 AS al2 FROM t2 WHERE n <> 9
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (20, 'fp')
DELETE FROM t2 WHERE c > c
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -43, 'slh'), (3, 0, NULL, NULL), (2, 4, 20, 'z')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT s FROM t3 WHERE s < 'ipmlh'
SELECT * FROM t3
COMMIT
SELECT b - 3 AS al0, b, b FROM t2 WHERE n > a
INSERT INTO t3 (k, s) VALUES (10, 'ix')
BEGIN
SELECT * FROM t2 WHERE n - 4 <> 6
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 4, 'ukxwo'), (2, 0, -13, 'koyg'), (4, 2, 22, 'gn')
UPDATE t3 SET s = 'u' WHERE NOT ((k <= -21) OR (k < k))
SELECT 34, s, k % 7 FROM t3 WHERE k <= k
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -36, 'o')
UPDATE t1 SET name = name || 'sqkxy', v = v % -3
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 42, 'gtpso'), (2, 3, NULL, 'wcxy')
INSERT INTO t3 (k, s) VALUES (10, 'krka'), (29, 't')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'noncq'), (6, 0, 22, 'c')
DROP TABLE IF EXISTS t2
SELECT v AS al0, v % -3 AS al1, id / 2 AS al2 FROM t1 WHERE id >= id
INSERT INTO t1 (id, v, name) VALUES (5, -34, NULL), (36, 36, 'm')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'egqph'), (17, 'bhuw')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 38, 'q'), (5, 3, 6, NULL)
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'klk'
INSERT INTO t1 (id, v, name) VALUES (36, NULL, 'scoc'), (40, 3, 'gng'), (2, -49, 'uoyn')
SELECT s, k, s FROM t3 WHERE (k < k) OR ((s < s) OR (s IS NULL))
SELECT * FROM t2 WHERE ((b <> -32) OR (c < c)) AND (47 = 48)
INSERT INTO t1 (id, v, name) VALUES (25, 34, 'hpqzy')
INSERT INTO t1 (id, v, name) VALUES (36, 44, NULL), (13, -23, 'eeuy')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t3 WHERE k + 5 <= -32
UPDATE t2 SET c = c || 'xujp' WHERE 'dd' <= 'vt'
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b, c FROM t2 WHERE c >= c
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 5, 'fnkir'), (1, 2, NULL, 'jf'), (6, 6, 33, 'vug')
INSERT INTO t3 (k) VALUES (27)
SELECT * FROM t3 WHERE 'rhk' < 'ukht'
SELECT name FROM t1 WHERE name <= name
UPDATE t2 SET c = c || 'ivvul' WHERE (NOT (n < b)) OR (c = c)
DELETE FROM t2 WHERE (c IS NULL) AND ((c = c) AND (b < 15))
INSERT INTO t3 (k) VALUES (29)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -14, NULL)
DELETE FROM t3
SELECT k FROM t3 WHERE (s IS NULL) AND ((s || 'kv' < 'v') OR (k <> 1))
SELECT a, 8, n FROM t2 WHERE c <> 'ga'
SELECT * FROM t1 WHERE ((v + 4 <> 16) OR (name > name)) AND (v IS NULL)
UPDATE t2 SET c = c || 'uuk', n = n + 1
SELECT k / 3, k % 2 FROM t3 WHERE s > s
INSERT INTO t3 (k, s) VALUES (12, 'ttef')
ROLLBACK
BEGIN
SELECT * FROM t1 WHERE 'hh' > 'dmd'
INSERT INTO t1 (id, v, name) VALUES (15, 36, 'olt'), (10, -5, 'rac')
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, NULL, 'wzgen'), (2, 2, -44, 'xdnbe'), (0, 5, NULL, 'dpc')
UPDATE t2 SET n = n % 2, c = c || 'ccl'
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, NULL, 'govuz'), (28, 33, 'mwi'), (10, 13, NULL)
SELECT id, id + 4 AS al1 FROM t1 WHERE (name >= name) AND (('agzb' || name > 'xzo') AND (v <> -44))
INSERT INTO t3 (k, s) VALUES (5, NULL), (25, 'rtmu'), (24, 'qp')
DELETE FROM t3 WHERE (k < -44) AND (s >= s)
UPDATE t3 SET s = s || 'wje' WHERE k <> -17
INSERT INTO t3 (k, s) VALUES (21, 'g'), (17, 'r')
SELECT k AS al0, k / -3 AS al1 FROM t3
SELECT * FROM t3
SELECT c, c FROM t2 WHERE (NOT (n IS NULL)) OR (c || 'wai' <= 'mcw')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'c'), (26, -20, 'xtcka'), (20, -50, 'dw')
UPDATE t1 SET v = -18, name = name || 'z' WHERE 'p' >= 'zw'
SELECT id, name FROM t1 WHERE id = v
SELECT * FROM t1 WHERE (name <> 'nw') OR (id % 7 = 36)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT a, b - 9 AS al1 FROM t2 WHERE a + 1 > -19
INSERT INTO t1 (id, v, name) VALUES (36, 33, NULL), (16, 50, 'tg'), (12, -11, 'dtzbv')
UPDATE t3 SET s = 'ao' WHERE (s <> s) OR ((s IS NOT NULL) AND (s <= s))
UPDATE t2 SET c = 't' WHERE ('vj' >= 'hwenj') AND ((b <= n) AND (n - 3 < -32))
UPDATE t2 SET n = n - 6, c = 't'
DELETE FROM t2 WHERE NOT ((a % -3 >= -15) AND (a > 43))
INSERT INTO t1 (id, v, name) VALUES (22, -11, 'ifv')
COMMIT
BEGIN
UPDATE t3 SET s = 'z' WHERE k IS NULL
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -34, 'bzubk')
UPDATE t3 SET s = 'vy' WHERE s >= s
DELETE FROM t1 WHERE id < -15
UPDATE t3 SET s = s || 'k' WHERE 'i' || s <= 'iep'
INSERT INTO t3 (k, s) VALUES (9, 'ioab'), (5, NULL), (23, 'vdzcq')
UPDATE t1 SET v = v + 2
SELECT n, c, a AS al2 FROM t2 WHERE ((a >= n) AND (n % -3 = 26)) OR (NOT (c || 'i' >= 'fjjnq'))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b % 2 FROM t2 WHERE c >= 'n'
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -15, 'fhhbj'), (3, 2, -37, 'tgj')
SELECT * FROM t1 WHERE name = 'f'
DELETE FROM t1 WHERE v <= -20
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (16, 'z'), (13, 'lovl')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 37, 'zdmgm')
SELECT 48 FROM t3 WHERE NOT ((k <> -27) AND (k <> k))
UPDATE t2 SET n = -6, c = 'ebh' WHERE (c >= c) AND ((b - 5 < -43) OR (c IS NULL))
SELECT b + 1 FROM t2
SELECT b, a - 5 AS al1 FROM t2
INSERT INTO t1 (id, v, name) VALUES (31, -22, 'zsyx'), (19, 16, 'fzgek'), (36, -15, 's')
COMMIT
BEGIN
UPDATE t3 SET s = 'vq' WHERE s >= s
UPDATE t2 SET n = n + 5, c = 'nbm'
UPDATE t2 SET n = n + 3, c = 'wc'
INSERT INTO t3 (k, s) VALUES (22, 'ok'), (10, 'bucig'), (18, 'vxlxn')
SELECT * FROM t3 WHERE s <> s
INSERT INTO t1 (id, v, name) VALUES (3, 20, 'xk')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -23, NULL), (5, 5, 29, 'oin'), (3, 1, -40, NULL)
INSERT INTO t3 (k, s) VALUES (5, 'puftu')
SELECT c, b AS al1, a + 6 FROM t2 WHERE (NOT (c IS NOT NULL)) AND (n IS NOT NULL)
UPDATE t3 SET s = 'xh' WHERE s IS NOT NULL
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (26, 3, NULL), (19, -50, 'pqz'), (32, 23, 'hzby')
DELETE FROM t2 WHERE c <= c
UPDATE t1 SET v = v - 5, name = 'ecsa'
UPDATE t1 SET v = v - 5 WHERE (name || 'q' = 'hgt') AND ((name = name) OR (name > 'jrbfd'))
SELECT b / 3 AS al0, n, c FROM t2 WHERE c <= c
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v % 7
DELETE FROM t3 WHERE s < s
INSERT INTO t3 (k, s) VALUES (9, 'z'), (23, 'rtsju'), (2, 'x')
UPDATE t1 SET name = 'pwypg', v = v - 1
SELECT k AS al0, k % 3 AS al1, k FROM t3 WHERE k > k
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -36, 'tr'), (5, 2, -22, 'sdc')
UPDATE t1 SET v = v % -3 WHERE name = 'g'
UPDATE t3 SET s = s || 'kvbw'
UPDATE t2 SET c = c || 'ibtl' WHERE ((b IS NOT NULL) OR (c > c)) AND (c IS NULL)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'axk')
UPDATE t1 SET name = 'ee', v = v % -3 WHERE name >= name
SELECT -31, k FROM t3 WHERE s > s
SELECT * FROM t3 WHERE k >= k
DELETE FROM t1 WHERE (name || 'lb' <= 'gqrjv') OR (id >= -11)
SELECT id, id, id - 3 AS al2 FROM t1
DELETE FROM t3
DELETE FROM t1 WHERE ((id IS NULL) AND (v >= v)) AND (name <> name)
SELECT 13 AS al0, a - 8 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'cnki' WHERE (b = b) AND ((b <> 45) OR (c || 'usyt' <> 'jw'))
INSERT INTO t1 (id, v, name) VALUES (33, -19, 'bpaw'), (15, NULL, 'i')
INSERT INTO t3 (k, s) VALUES (9, 'skjf'), (29, 'daz')
UPDATE t1 SET name = name || 'wfq'
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE (NOT (c IS NOT NULL)) AND ((c < 'kinq') AND (n <= b))
DROP TABLE t3
DELETE FROM t3 WHERE s <> s
DELETE FROM t3
UPDATE t2 SET n = -24, c = c || 'o' WHERE a - 3 >= 49
INSERT INTO t3 (k) VALUES (19)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -6, 'iyk')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (17, 'bkn'), (20, 'wmapa')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DROP TABLE IF EXISTS t1
DELETE FROM t2 WHERE ('w' <> 'hto') AND (c || 'jseqz' > 'qadcs')
COMMIT
BEGIN
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (26, -38, 'aid'), (14, -43, 'p')
SELECT * FROM t1 WHERE v <= id
UPDATE t3 SET s = s || 'fnx'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'f'), (12, 'u')
SELECT * FROM t1 WHERE (name IS NULL) AND (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -30, 'ptle')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT id, id + 3, v AS al2 FROM t1 WHERE id < id
DELETE FROM t3
COMMIT
SELECT c FROM t2 WHERE ((n >= n) OR (b <> n)) OR (NOT (c > c))
BEGIN
DELETE FROM t2 WHERE NOT (n IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (26, 50, 'sslj'), (-4, NULL, 'zlt')
SELECT name, v / 7 AS al1 FROM t1 WHERE -10 < 18
SELECT c, a FROM t2
UPDATE t3 SET s = 't' WHERE k IS NULL
SELECT k, -10 FROM t3
SELECT c FROM t2 WHERE ((a <> a) AND (b >= 38)) AND (c < c)
COMMIT
SELECT s, k + 4 AS al1 FROM t3 WHERE NOT (s IS NULL)
UPDATE t1 SET name = name || 'qywgn', v = v + 3 WHERE (name < name) OR (NOT (name = name))
BEGIN
UPDATE t3 SET s = s || 'ezpkd'
SELECT * FROM t2
UPDATE t2 SET n = n - 5 WHERE c IS NULL
SELECT v, id FROM t1
SELECT v, v % 3 FROM t1
UPDATE t2 SET c = 'btn'
SELECT 31, a + 2 AS al1, n AS al2 FROM t2 WHERE (NOT (b >= b)) AND (n > a)
DELETE FROM t2 WHERE ('gd' <= 'ltvws') AND (c >= c)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = -39 WHERE (v - 9 <> 36) AND ('zssmt' || name < 'xp')
SELECT id AS al0, v FROM t1 WHERE 'pvwqc' || name <= 'lkzwb'
INSERT INTO t1 (id, v, name) VALUES (12, -8, 'hrsb'), (18, 8, 'nb'), (39, NULL, 'v')
INSERT INTO t1 (id, v, name) VALUES (-1, -17, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -50, 'fj'), (5, 1, 11, 'mpdqh')
UPDATE t3 SET s = 'g' WHERE s >= s
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'woms' WHERE k % 2 >= 13
UPDATE t2 SET n = 25, c = c || 'tic'
SELECT * FROM t1 WHERE id IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -20, 'xncwt'), (0, 6, -21, 'z')
SELECT k - 1, s, k FROM t3 WHERE NOT (s <> s)
UPDATE t2 SET n = n + 8 WHERE a <= b
SELECT v FROM t1 WHERE id > id
DELETE FROM t2 WHERE ((8 = 10) OR (n + 8 >= 3)) OR ((c > c) AND (c <= 'rdluf'))
INSERT INTO t1 (id, v, name) VALUES (26, -48, 'u'), (33, NULL, 'rotu'), (29, 29, 'wyc')
SELECT v AS al0 FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
BEGIN
UPDATE t1 SET v = v % 7, name = name || 'wnu' WHERE id < 35
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT id % 3 FROM t1
SELECT * FROM t2 WHERE c IS NOT NULL
DELETE FROM t2
SELECT * FROM t2
SELECT * FROM t3 WHERE NOT (s || 'rdm' = 'qtxoq')
SELECT s, k FROM t3 WHERE ((s IS NOT NULL) OR (s <= s)) OR (NOT (k < k))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'eghl', v = v + 7 WHERE v IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -27, 'toctm'), (1, 4, 5, 'ssn')
SELECT k, s, k FROM t3 WHERE 'qasn' || s >= 'hvdmb'
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 24, 'fyjff'), (1, 0, 16, 'iodh')
SELECT b - 5 AS al0, c FROM t2 WHERE (c <> c) OR (c IS NULL)
INSERT INTO t1 (id, v, name) VALUES (-1, NULL, 'hlc')
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -2, 'sjxl'), (2, 3, -44, 'byzd')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 3, name = name || 'dxjvc' WHERE v <> -29
SELECT s, s FROM t3
INSERT INTO t3 (k, s) VALUES (20, 'bbew'), (11, 'gsvzy'), (24, 'ao')
UPDATE t2 SET c = c || 'nakhh', n = 28 WHERE a <> -35
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT c, c FROM t2 WHERE ((b >= 45) OR (c >= c)) OR (b >= n)
COMMIT
BEGIN
SELECT k, k AS al1, s FROM t3 WHERE (k <= k) AND (s <= s)
SELECT k AS al0, k AS al1 FROM t3
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = 'kx' WHERE -38 <> -9
INSERT INTO t3 (k) VALUES (3)
SELECT * FROM t3 WHERE NOT (s IS NOT NULL)
ROLLBACK
UPDATE t1 SET v = -36, name = name || 'nkm' WHERE v % -3 < -24
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'm' WHERE b * 2 <> 26
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t1
UPDATE t1 SET v = v % 7
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -1, 'vtnx'), (0, 0, NULL, 'hzpbp'), (1, 5, -12, 'qagia')
DELETE FROM t1 WHERE ((id < id) AND (name IS NULL)) OR (id = 34)
SELECT * FROM t2 WHERE (c > c) AND ((c <= c) AND (a % -3 > -10))
UPDATE t3 SET s = s || 'pvcta'
UPDATE t3 SET s = 'gwaqk' WHERE s <> s
DELETE FROM t2 WHERE (n <= -33) AND (c IS NULL)
SELECT s, s FROM t3
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 2, NULL), (3, 3, -29, 'yf'), (0, 6, -25, 's')
UPDATE t3 SET s = 'un' WHERE s IS NOT NULL
COMMIT
BEGIN
SELECT * FROM t3 WHERE k >= k
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (7, NULL, 'wsm'), (3, 41, 'tpmwq')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 8, 'koco'), (1, 6, -39, 'vndw'), (5, 3, 21, 'e')
SELECT c, c FROM t2
SELECT a, a, b FROM t2 WHERE b <> b
SELECT c, c, n FROM t2
INSERT INTO t3 (k, s) VALUES (4, 'ak'), (8, 'n'), (29, NULL)
INSERT INTO t3 (k, s) VALUES (5, 'krjy')
SELECT name, name FROM t1 WHERE name IS NULL
DELETE FROM t3 WHERE k + 3 <= -45
SELECT k % 7 AS al0, k / -3 FROM t3 WHERE ((s = s) OR (k <= -28)) AND (k < k)
COMMIT
BEGIN
SELECT n FROM t2
UPDATE t1 SET v = v + 1, name = name || 'nijo' WHERE (id >= id) AND ((name < name) OR (id <> id))
SELECT a - 7 AS al0, b AS al1 FROM t2 WHERE (a > b) AND ((a > b) AND (c <= c))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'uit'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t1 (id, v, name) VALUES (32, -35, 'zid'), (12, -12, 'nv')
SELECT * FROM t2 WHERE b <> b
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, NULL, 'nsr'), (4, 0, -40, 'v')
SELECT name FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = name || 'z' WHERE name <> name
INSERT INTO t1 (id, v, name) VALUES (-2, -17, NULL)
DELETE FROM t3 WHERE s <> s
INSERT INTO t1 (id, v, name) VALUES (25, -46, 'spcyo'), (14, 34, NULL), (23, -26, 'llim')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'x'
DELETE FROM t3 WHERE (NOT (k IS NULL)) OR (NOT (k IS NULL))
INSERT INTO t3 (k, s) VALUES (0, 'wjunp'), (5, 'ox'), (5, 'bfqtl')
UPDATE t3 SET s = s || 'ibztm' WHERE 'guobf' || s > 'ykv'
INSERT INTO t1 (id, v, name) VALUES (17, -46, 'zxq'), (-5, -40, 'bir')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, NULL, 'gj'), (3, 5, -12, NULL), (4, 1, -22, 'lp')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'e'
UPDATE t3 SET s = 'gn'
UPDATE t1 SET name = 'trxv', v = v + 8 WHERE (NOT ('om' || name > 'ww')) OR ((name > name) OR (v IS NOT NULL))
UPDATE t1 SET v = v - 4 WHERE id + 7 >= -24
SELECT k, k, k + 3 FROM t3 WHERE NOT ((k = k) AND (k + 5 > 12))
INSERT INTO t3 (k, s) VALUES (15, 'r')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -14, 'tcj'), (2, 0, 1, 'pe')
DELETE FROM t1 WHERE ('mnf' || name <= 'nuomd') AND (49 = -44)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4, name = 'flogu' WHERE NOT ((id = -21) OR (v IS NULL))
COMMIT
BEGIN
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (-4, 43, 'hp'), (34, -33, 'd')
SELECT k + 3 AS al0, -8 AS al1 FROM t3 WHERE k IS NOT NULL
SELECT k, k + 9 FROM t3 WHERE (NOT (k < -12)) AND (NOT (k >= -1))
DELETE FROM t1 WHERE (NOT (id < -23)) AND (v IS NOT NULL)
SELECT v, v, name FROM t1 WHERE NOT (NOT (v <= v))
SELECT * FROM t1 WHERE id % 2 >= -12
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, b, c FROM t2 WHERE (NOT (c <> c)) OR (a > -25)
SELECT s, k + 2, s FROM t3 WHERE s >= s
SELECT n, b AS al1, a + 8 FROM t2 WHERE (NOT (n * 3 = 8)) AND (n <> -16)
SELECT name, v AS al1 FROM t1 WHERE ((name < 'tpzw') AND (v <= id)) AND ((id <= id) AND (v <> id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 33, NULL), (1, 4, -39, 'lz')
INSERT INTO t3 (k, s) VALUES (18, 'k')
SELECT k + 2, k FROM t3 WHERE -11 < 18
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (19, 'onm'), (29, 'qxj'), (29, 'hy')
SELECT k AS al0, k + 5 FROM t3 WHERE s IS NOT NULL
DELETE FROM t2 WHERE NOT (NOT (c >= 'dz'))
SELECT * FROM t2 WHERE ((c IS NOT NULL) AND (a <> n)) OR (c || 'mff' > 'wxihe')
SELECT * FROM t3 WHERE ((s IS NOT NULL) AND (s <= s)) AND (s || 'utav' <= 's')
UPDATE t1 SET name = name || 'ghjma', v = v - 8
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3
SELECT a + 5, b FROM t2 WHERE (NOT ('ibk' > 't')) OR ((a * 2 <= -3) AND (c > c))
INSERT INTO t1 (id, v, name) VALUES (23, 42, 'p'), (40, 37, 'my'), (-3, -31, 'ghbw')
DELETE FROM t3
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t2 SET n = n + 5, c = c || 'o' WHERE c IS NULL
DROP TABLE t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'tlc' WHERE (NOT (s IS NOT NULL)) AND ((s >= 'kl') OR (k * 3 <= -1))
SELECT a, b / 2 FROM t2 WHERE (NOT (c = c)) OR (('jctti' <> 'cvlqn') OR (c <= c))
SELECT * FROM t2 WHERE NOT ((a = 36) AND (b <> b))
UPDATE t2 SET c = 'akmz', n = n + 4 WHERE n <= b
INSERT INTO t1 (id, v, name) VALUES (27, 16, NULL), (-3, -9, 'gw'), (30, -27, 'qopzu')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = s || 's'
UPDATE t1 SET v = v % 2 WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (34, -31, 'xcgex'), (38, -39, NULL), (16, 3, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'jdgn')
INSERT INTO t3 (k, s) VALUES (3, 'xpcgj')
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, NULL, 'qiid'), (1, 0, 47, 'ymqnd')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, NULL, 'hvz'), (1, 1, -16, NULL), (1, 5, -1, 'akih')
INSERT INTO t3 (k, s) VALUES (21, 'ttg'), (12, 'e')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'br'), (37, -37, 'irzx'), (40, NULL, 'm')
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (26, 'pgqt'), (1, NULL), (4, 'ymg')
INSERT INTO t1 (id, v, name) VALUES (30, -6, NULL), (39, -46, NULL), (9, -39, 'xp')
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, NULL, NULL)
SELECT * FROM t1 WHERE v = v
COMMIT
BEGIN
DELETE FROM t2 WHERE b <= b
DELETE FROM t3
UPDATE t2 SET n = n % 3, c = c || 'nowu' WHERE c < c
DELETE FROM t2 WHERE ((c IS NULL) OR ('te' || c < 'j')) AND (n % 7 < -14)
SELECT name, id - 2 AS al1 FROM t1 WHERE (v > v) AND (v + 7 <= 26)
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 15, 'qp'), (0, 4, 25, 'pnvn'), (2, 0, 1, 'w')
SELECT * FROM t3 WHERE k IS NOT NULL
SELECT b - 9, a AS al1, c FROM t2 WHERE (NOT (n IS NULL)) AND (NOT (n IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (34, 31, 'anb'), (9, -41, 'sf')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
SELECT k / -3 AS al0 FROM t3 WHERE (k IS NULL) OR ((k - 1 >= -31) AND (k + 8 > -50))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT v AS al0, v / 3, v + 9 AS al2 FROM t1 WHERE ((v > id) OR (v <= id)) AND (id <= 39)
UPDATE t3 SET s = s || 'lpfrr' WHERE NOT (NOT (k > k))
DELETE FROM t1 WHERE 'ei' || name >= 'imqh'
UPDATE t1 SET v = v % 7 WHERE (name IS NULL) OR (NOT (name > name))
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'jgsv'), (22, 32, 'nijhw'), (36, -25, 'egfwb')
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (14, -23, 'qdomt')
SELECT id, v FROM t1
INSERT INTO t3 (k) VALUES (3)
UPDATE t2 SET n = 32, c = c || 'fptjx'
INSERT INTO t1 (id, v, name) VALUES (37, 24, 'n')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t3 SET s = 'jigb' WHERE 'jbo' <> 'cels'
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 17, 'gf'), (5, 6, 21, NULL)
INSERT INTO t1 (id, v, name) VALUES (1, -18, 'o'), (39, NULL, NULL)
UPDATE t2 SET n = 38 WHERE c = c
INSERT INTO t3 (k) VALUES (18)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, NULL, 'zdept'), (0, -5, 'kebw')
INSERT INTO t1 (id, v, name) VALUES (20, -21, NULL), (40, -36, NULL), (15, 14, 'mkml')
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, NULL, 'ij')
SELECT n + 8, n, n + 1 AS al2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (21, 36, 'rusm'), (30, 8, 'mcley')
COMMIT
BEGIN
SELECT id, id % 3 AS al1, id AS al2 FROM t1 WHERE (NOT (id <> v)) AND (id - 4 = 12)
SELECT * FROM t1 WHERE name < 'zbzde'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT s, s FROM t3 WHERE NOT (s <> s)
SELECT a AS al0, a AS al1, n FROM t2 WHERE n <= a
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id / 2 AS al0 FROM t1 WHERE ((v IS NOT NULL) OR (id IS NULL)) AND (id <> id)
SELECT v, name, name FROM t1 WHERE (NOT (v + 3 <= -20)) OR ((name < name) AND (name IS NOT NULL))
DELETE FROM t3 WHERE NOT (('tvek' = 'cqy') OR (s || 'vhw' = 'm'))
UPDATE t2 SET c = 't', n = -31 WHERE (c <> c) OR (c < c)
INSERT INTO t3 (k, s) VALUES (4, NULL), (14, 'uuc'), (4, NULL)
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'phfld')
SELECT n FROM t2 WHERE (b + 1 = -22) AND (c IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 46, 'ofid'), (1, 2, 39, 'oelxh'), (3, 6, NULL, 'tjwki')
INSERT INTO t3 (k) VALUES (6)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT a FROM t2 WHERE ((b % -3 <> 12) OR (b = b)) OR ((c > 'log') OR (a <> b))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (14, 48, 'ru'), (20, 20, 'f')
DROP TABLE IF EXISTS t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE k >= 6
UPDATE t3 SET s = s || 'nzxu'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT s, k + 7 AS al1 FROM t3 WHERE NOT (k = 37)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -20, 'ine')
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
SELECT s, k, k + 7 AS al2 FROM t3 WHERE ((-27 >= -23) OR (k IS NULL)) AND (k <= k)
SELECT b + 8 AS al0 FROM t2
DELETE FROM t3
COMMIT
SELECT a, b, n / -3 AS al2 FROM t2 WHERE n IS NULL
BEGIN
SELECT k + 9 AS al0 FROM t3 WHERE s > s
DELETE FROM t2 WHERE NOT (c IS NOT NULL)
UPDATE t2 SET c = NULL, n = n + 2 WHERE (NOT (a - 9 <= -3)) OR (n <> n)
DELETE FROM t2 WHERE ((n * 2 <= 17) AND (0 = -45)) OR (NOT (n + 1 > -20))
UPDATE t1 SET v = -29 WHERE NOT (NOT (name || 'ex' <> 'tx'))
UPDATE t1 SET name = 'n', v = v - 7 WHERE (id = v) AND ((v > -31) AND (name || 'lcgg' = 'n'))
SELECT id - 8 AS al0, id FROM t1 WHERE NOT (id = -13)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (21, 'mk')
INSERT INTO t3 (k) VALUES (27), (27)
SELECT id FROM t1 WHERE (v IS NOT NULL) OR (v - 1 >= 15)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET c = 'mo', n = n + 1 WHERE ((n <> 48) OR (n - 9 = -35)) AND ((c = c) AND (a = 12))
SELECT b, c, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (20, -11, 'z')
DELETE FROM t1 WHERE (v - 3 = -30) OR (('qzgs' || name < 'lrr') AND (id < -34))
DELETE FROM t1 WHERE (NOT (name >= name)) AND ('babt' || name <> 'rzx')
SELECT * FROM t2 WHERE a - 7 <= -42
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = NULL, v = v % 2 WHERE v <> id
COMMIT
BEGIN
UPDATE t3 SET s = 'q'
INSERT INTO t1 (id, v, name) VALUES (31, -26, 'vtcw'), (18, -21, 'bplmq'), (-4, 28, NULL)
SELECT b, b + 4 AS al1, -48 FROM t2 WHERE ((n % -3 <= -14) OR (b > 6)) AND ((b < -11) OR (c || 'qe' > 'oel'))
INSERT INTO t1 (id, v, name) VALUES (-1, -8, 'tbcmr'), (10, -3, 'oyog')
UPDATE t2 SET c = 'wsw', n = n - 3 WHERE (c IS NULL) AND ((n >= b) AND (b > n))
UPDATE t1 SET v = v + 7
UPDATE t2 SET c = c || 'yawe' WHERE ((n >= a) AND (19 <= 0)) OR (c <= c)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'fd')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET n = 47 WHERE NOT (NOT (c || 'axyf' < 'gyga'))
SELECT a, a FROM t2 WHERE c >= c
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 40, 'kopa'), (6, 3, 8, NULL), (4, 2, 41, 'eo')
DROP TABLE IF EXISTS t1
SELECT v, v FROM t1 WHERE NOT (v = id)
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -23, 'x')
SELECT name, name, name FROM t1
INSERT INTO t1 (id, v, name) VALUES (29, 13, 'fhh'), (7, NULL, 'n'), (20, 41, 'dem')
COMMIT
SELECT n FROM t2 WHERE c < c
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b, b FROM t2 WHERE ((c > c) AND (c >= c)) OR (c IS NULL)
DELETE FROM t3
DELETE FROM t2 WHERE b * 2 < -35
SELECT * FROM t2 WHERE (c > c) AND (NOT (c <= c))
DELETE FROM t3 WHERE s < s
INSERT INTO t1 (id, v, name) VALUES (40, 20, 'a'), (15, 36, 'ugh')
SELECT k FROM t3 WHERE 'v' >= 'ivkg'
DELETE FROM t1 WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (11, 15, NULL)
UPDATE t1 SET v = v - 6 WHERE (id IS NOT NULL) AND (v <= v)
UPDATE t1 SET name = name || 'rlsdc', v = -18 WHERE (('qeg' < 'etnv') OR (v <= -10)) AND ((id + 8 >= -29) AND (id + 8 >= 18))
SELECT * FROM t3 WHERE (s = 'vfeho') AND ((s < s) OR (s || 'rs' <= 'yuf'))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 33, 'agzzc')
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT b, c, b - 8 AS al2 FROM t2 WHERE a = a
SELECT * FROM t3 WHERE s >= s
SELECT b, a AS al1, c FROM t2 WHERE ((-6 > 19) AND (c = c)) AND (NOT (c <= c))
DELETE FROM t2
UPDATE t2 SET c = c || 'eoqw', n = n % 2 WHERE c <> c
SELECT s FROM t3
COMMIT
SELECT s, s, k + 6 FROM t3 WHERE k IS NOT NULL
BEGIN
SELECT a, n, b FROM t2 WHERE 45 <> -46
SELECT n + 9 FROM t2 WHERE c IS NOT NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -35, 'ro'), (5, 3, 15, 'riayi'), (4, 5, -42, 'zb')
DROP TABLE IF EXISTS t1
SELECT c, c, a AS al2 FROM t2 WHERE n - 6 < 40
UPDATE t2 SET n = -38 WHERE ((b <= -1) AND ('d' || c < 'e')) OR (NOT (c || 'n' <= 'oxyx'))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
SELECT s, k - 1, s FROM t3 WHERE 39 >= 6
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT b FROM t2 WHERE (NOT (c || 'o' > 'tdmkc')) AND ((c <> c) AND ('hfxtx' >= 'kxxdk'))
INSERT INTO t1 (id, v, name) VALUES (40, 26, 'ivq'), (37, -49, 'nj')
DELETE FROM t2 WHERE a + 8 = 18
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 25, 'nlq')
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -3, 'qkk')
UPDATE t2 SET c = 'tqldf'
SELECT * FROM t2
SELECT k, k FROM t3 WHERE s <= 'mooi'
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (10), (8)
UPDATE t1 SET v = v % 3 WHERE ((v >= id) AND (name || 'hitwf' >= 'ryju')) AND (id > id)
UPDATE t2 SET c = c || 'zgv', n = 43 WHERE ((c <> c) OR (n >= a)) AND ((a IS NULL) AND (c IS NULL))
UPDATE t1 SET v = 24 WHERE (28 = -1) OR (v >= id)
SELECT * FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (29, 'zkrej'), (0, NULL)
INSERT INTO t3 (k, s) VALUES (17, 'fo'), (13, NULL), (7, 'ink')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -41, 'r'), (6, 4, 35, 'il')
SELECT c, a AS al1 FROM t2 WHERE c > c
SELECT * FROM t2
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -19, 'vdyx'), (4, 1, 12, 'bgc'), (0, 0, NULL, 'fd')
DROP TABLE IF EXISTS t3
DELETE FROM t3 WHERE NOT (NOT (s IS NULL))
COMMIT
SELECT s, k, k FROM t3 WHERE (k % 7 < 41) AND (s IS NULL)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 10, 'gtyh'), (5, 2, -30, 'q'), (6, 0, -42, 'yxn')
SELECT * FROM t1
UPDATE t1 SET v = v + 9, name = 'tk' WHERE (id < v) AND (NOT (id < id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 36, NULL)
INSERT INTO t1 (id, v, name) VALUES (37, 7, 'mip'), (24, -35, 'd')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET c = c || 'a' WHERE n IS NULL
UPDATE t1 SET name = name || 'to', v = v % -3 WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (30, 11, 'gctof'), (2, 16, 'ojnd'), (15, 3, 'ed')
INSERT INTO t3 (k, s) VALUES (15, 'dqb')
UPDATE t3 SET s = 'cldw'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (12, 'eadc')
SELECT name FROM t1 WHERE (('uyp' || name > 's') OR (name IS NOT NULL)) OR ((v < 7) AND (v - 6 > 21))
SELECT * FROM t3 WHERE (NOT (s > s)) OR (k < -42)
COMMIT
BEGIN
UPDATE t1 SET v = v + 2 WHERE NOT (id < -48)
UPDATE t3 SET s = s || 'faei'
DELETE FROM t1 WHERE id <= -32
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'xwquz', v = v % 3
UPDATE t3 SET s = 'swrrn'
INSERT INTO t1 (id, v, name) VALUES (28, 36, 'flox'), (16, -34, 'wxpgg')
UPDATE t3 SET s = s || 'pm' WHERE (k - 4 < 7) OR (NOT (s = s))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 31, 'hgot'), (4, 4, 44, 'y'), (2, 2, -28, NULL)
SELECT b - 7, a, n FROM t2 WHERE NOT (c = c)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -49, NULL)
UPDATE t3 SET s = s || 'ek'
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1
UPDATE t3 SET s = 'exs' WHERE (NOT (s >= s)) AND (k < k)
SELECT c, n FROM t2 WHERE NOT ((c IS NULL) OR (n * 3 < -24))
UPDATE t1 SET name = 'yizp'
SELECT name FROM t1 WHERE (NOT (v + 3 <> 9)) OR (name <> name)
INSERT INTO t3 (k) VALUES (2), (6), (3)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = s || 'rh' WHERE (k >= k) AND (NOT (s < s))
DELETE FROM t3 WHERE NOT (k % -3 <= 7)
INSERT INTO t3 (k, s) VALUES (26, 'ucjjy')
DELETE FROM t2
UPDATE t3 SET s = s || 'fe' WHERE k = k
COMMIT
SELECT v AS al0 FROM t1 WHERE v = id
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 22, 'ptlh'), (6, 4, -48, 'smn'), (1, 4, 12, 'jf')
BEGIN
UPDATE t1 SET v = v + 3
SELECT k FROM t3
UPDATE t1 SET v = v % 7
SELECT * FROM t2
UPDATE t2 SET n = n - 8, c = 'h' WHERE NOT ((c > 'n') OR (b - 7 < -38))
SELECT n AS al0, a + 7 AS al1, n - 5 FROM t2 WHERE n + 9 = 47
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'rjstq'), (4, 5, -21, 'wj')
SELECT a % 7, a, b - 5 FROM t2
INSERT INTO t3 (k) VALUES (30)
UPDATE t3 SET s = s || 'vriy' WHERE (k <= -4) OR ('cwv' >= 'bh')
SELECT v, id - 2 FROM t1 WHERE (id <= 33) AND ((v IS NULL) OR (v = -21))
INSERT INTO t1 (id, v, name) VALUES (33, -5, 'yd'), (22, NULL, 'k'), (11, -46, 'gfo')
COMMIT
SELECT k - 7 FROM t3 WHERE ('mhyz' < 'j') AND (k IS NULL)
UPDATE t2 SET n = -2
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, 0, 'wo')
SELECT n + 8 AS al0 FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT name, id - 9 FROM t1
DROP TABLE IF EXISTS t1
UPDATE t1 SET name = 'pc', v = v % 3 WHERE ((v < id) AND ('yo' || name <> 'uka')) AND (v * 3 > 37)
SELECT k AS al0, k AS al1 FROM t3 WHERE s <> s
COMMIT
BEGIN
SELECT * FROM t2
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET v = v - 6 WHERE 4 <> -31
INSERT INTO t3 (k, s) VALUES (4, 'u'), (30, 'uz'), (22, 'tah')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT v FROM t1 WHERE v <> 10
UPDATE t2 SET c = c || 'v', n = 4
SELECT * FROM t3 WHERE NOT (NOT (s || 'xgpsp' > 'tfxok'))
COMMIT
DELETE FROM t3
BEGIN
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (19, 'qkfam'), (23, 'sxbn'), (24, 'ml')
INSERT INTO t1 (id, v, name) VALUES (7, -14, 'vjpr'), (26, NULL, 'ud')
DELETE FROM t1 WHERE NOT (v >= v)
INSERT INTO t3 (k, s) VALUES (2, 'mxo')
SELECT a FROM t2 WHERE NOT ('jwws' || c >= 'mjz')
INSERT INTO t1 (id, v, name) VALUES (26, 35, 'nhsd'), (37, NULL, 'syc')
SELECT k FROM t3 WHERE NOT (s <> s)
INSERT INTO t3 (k, s) VALUES (23, 'h')
INSERT INTO t3 (k, s) VALUES (6, 'b'), (21, 'lw'), (28, 'kstr')
SELECT id, v % 2 AS al1, name FROM t1 WHERE (v <> 4) AND (v IS NULL)
DELETE FROM t3 WHERE (NOT (s = s)) OR (k - 3 <> 32)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t3 WHERE (k + 5 = 11) AND (NOT (k IS NULL))
DELETE FROM t1 WHERE name IS NOT NULL
UPDATE t2 SET n = n - 7 WHERE a IS NOT NULL
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (15, 2, NULL), (36, -44, 'ciorw'), (15, -34, 'gm')
UPDATE t3 SET s = s || 'lvjuv' WHERE ((s IS NULL) AND (k < -34)) OR (k >= k)
SELECT k / 2 AS al0, k + 5 FROM t3 WHERE NOT (NOT (s || 'g' = 'usixr'))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 44, NULL), (0, 5, 40, 'oj'), (0, 3, -11, 'rim')
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, NULL, NULL), (6, 1, 18, 'p'), (5, 3, 50, NULL)
INSERT INTO t3 (k, s) VALUES (6, 'dormy'), (10, 'm')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT c, a FROM t2 WHERE b > a
INSERT INTO t1 (id, v, name) VALUES (39, -44, 'toyqi')
INSERT INTO t3 (k, s) VALUES (25, 'v')
UPDATE t3 SET s = 'a'
DELETE FROM t3 WHERE 'qdok' || s <= 'tixp'
UPDATE t3 SET s = 'fidp' WHERE (s > s) OR (NOT (s IS NULL))
SELECT a, c, a / 2 FROM t2 WHERE a > -37
INSERT INTO t1 (id, v, name) VALUES (37, -34, 'z'), (33, -36, 'du'), (-1, 30, 'robwz')
DELETE FROM t1 WHERE v IS NOT NULL
COMMIT
BEGIN
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (20)
UPDATE t1 SET v = v - 8 WHERE (v > v) AND (v + 4 = -45)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -40, 'jj')
DELETE FROM t2 WHERE (c < c) AND ((c <> 'pyu') AND (5 < 15))
SELECT * FROM t1 WHERE v <= v
COMMIT
BEGIN
DELETE FROM t3 WHERE NOT ('b' || s > 'h')
INSERT INTO t3 (k, s) VALUES (9, 'tdai'), (29, 'kn'), (6, 'jtie')
SELECT a, 39, n FROM t2 WHERE (c = c) OR (c <> c)
SELECT * FROM t1
UPDATE t3 SET s = s || 'ouinq' WHERE NOT ((s > s) AND (k * 2 > 16))
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 35, 'z'), (3, 3, -11, NULL)
ROLLBACK
BEGIN
SELECT * FROM t1 WHERE id + 5 <= -18
UPDATE t2 SET c = 'z'
DELETE FROM t1 WHERE name <= name
SELECT b AS al0, c FROM t2 WHERE (NOT (b >= b)) OR (NOT (b + 4 >= 28))
SELECT k % 2 FROM t3 WHERE (k <> k) AND (k > -37)
COMMIT
BEGIN
UPDATE t2 SET c = c || 'b'
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t2 SET c = 'wz', n = n + 9
SELECT a FROM t2
DELETE FROM t1 WHERE id = id
INSERT INTO t3 (k) VALUES (10), (12)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'v'), (29, -28, 'hm'), (1, -13, 'l')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (3, 'g'), (10, 't')
INSERT INTO t3 (k, s) VALUES (16, 'o'), (5, 'gjgev'), (8, 'yt')
INSERT INTO t1 (id, v, name) VALUES (26, -19, 'i'), (29, 45, 'g')
SELECT name FROM t1
SELECT k + 5 AS al0, k FROM t3 WHERE s || 'wodx' < 'hicd'
UPDATE t2 SET c = c || 'lzbgi'
SELECT c FROM t2 WHERE ((a + 8 <> -19) AND (b = b)) AND ((a % 7 > -18) AND (n - 4 <> -2))
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (-5, -47, 'pb'), (22, -47, 'nulb')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 3, 'v'), (6, 6, 7, 'iw')
COMMIT
UPDATE t1 SET v = 35 WHERE ((id > id) AND (id > v)) AND (name >= name)
BEGIN
UPDATE t3 SET s = 'k' WHERE k <> 7
SELECT c, c FROM t2 WHERE NOT (a IS NULL)
INSERT INTO t3 (k) VALUES (10), (26), (8)
DELETE FROM t1 WHERE ((id = -26) AND (name > name)) AND (('de' > 'pi') AND (id = -33))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (33, 11, 'f'), (13, -28, 't')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b % -3 AS al0, n + 6 FROM t2 WHERE NOT (b = b)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
DELETE FROM t3 WHERE (s IS NOT NULL) OR (('n' || s <> 'kxvdw') AND (s < s))
COMMIT
BEGIN
UPDATE t1 SET name = name || 'u', v = 33 WHERE (name || 'hyebd' <> 'fukvh') AND ((v < id) AND (v = -46))
INSERT INTO t3 (k) VALUES (2)
SELECT s, k + 9, k / -3 AS al2 FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 42, 'coqk')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'hjnu' WHERE k % 3 < 43
SELECT k, k, k AS al2 FROM t3 WHERE s < s
INSERT INTO t3 (k) VALUES (20), (21)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 9, 'l'), (4, 1, NULL, 'x'), (6, 4, 46, 'riza')
INSERT INTO t1 (id, v, name) VALUES (22, 23, 'y'), (39, NULL, NULL), (29, 47, NULL)
SELECT n / 7 AS al0, b FROM t2 WHERE c > 'kpigk'
SELECT k + 9 FROM t3 WHERE NOT ('jwrbl' <> 'etu')
UPDATE t3 SET s = s || 'gu'
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 12, 'y')
UPDATE t2 SET c = c || 'ordz', n = n + 8
ROLLBACK
BEGIN
SELECT * FROM t1
SELECT * FROM t2 WHERE ((n >= 22) OR (b <> -1)) AND ((b > -2) OR (c <> c))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'ixzho' WHERE NOT ((k < k) AND (k <> k))
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -31, 'ncoz')
UPDATE t2 SET c = c || 'zff', n = n - 7 WHERE ((c IS NOT NULL) AND (a = 40)) OR (NOT (c IS NULL))
UPDATE t2 SET c = 'xlbe'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2 WHERE n = 47
INSERT INTO t1 (id, v, name) VALUES (13, -23, 'n'), (5, 1, 'uiezu')
INSERT INTO t1 (id, v, name) VALUES (17, 34, 'f')
COMMIT
BEGIN
UPDATE t1 SET name = 'zza', v = v % 2
INSERT INTO t3 (k, s) VALUES (12, NULL), (1, NULL)
UPDATE t3 SET s = s || 'v'
SELECT b % 7 AS al0, n, -32 AS al2 FROM t2
UPDATE t2 SET c = c || 'lx', n = 40 WHERE (c >= c) OR (b % 2 <= 48)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t2 SET n = n - 1, c = 'f' WHERE c >= c
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, NULL, 'zcoc')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, NULL), (1, 2, NULL, 'mmj')
COMMIT
BEGIN
SELECT c, c FROM t2 WHERE c = c
SELECT * FROM t1
SELECT b + 4 AS al0, n, b AS al2 FROM t2
SELECT s FROM t3 WHERE (k % 3 < -16) AND (k > 20)
DELETE FROM t2 WHERE ((c > c) AND (b * 3 <> 50)) OR (n - 5 <= -50)
UPDATE t2 SET n = n - 4, c = 'som' WHERE (n IS NULL) OR ((n <= b) AND (n = b))
SELECT a / 2, n AS al1, n FROM t2
INSERT INTO t3 (k, s) VALUES (9, 'onfdz')
SELECT b, a, b FROM t2 WHERE n = 26
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (30, 17, 'gv')
UPDATE t2 SET c = 'fivr' WHERE ('mpw' <= 'k') AND (NOT (n < a))
SELECT v + 1 AS al0, id FROM t1 WHERE name IS NOT NULL
SELECT name FROM t1 WHERE NOT (('jkhz' || name < 'i') OR ('li' <= 'w'))
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -15, 'zyav')
ROLLBACK
UPDATE t3 SET s = s || 'wnyg' WHERE (s < s) AND ('i' <= 'arz')
BEGIN
DELETE FROM t1 WHERE (v IS NULL) OR (('wh' <= 't') AND (name IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 48, 'w'), (5, 3, -26, 'cmhxd'), (2, 0, 43, 'ngwe')
INSERT INTO t3 (k, s) VALUES (5, 'ywpkv'), (2, 'rpcy')
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 16, 'l'), (1, 2, -27, 'utadj')
SELECT c, a, c FROM t2 WHERE (b = 47) AND (NOT (b IS NOT NULL))
SELECT * FROM t3 WHERE ((k IS NOT NULL) AND ('jugzs' || s < 'igevr')) OR ((k = 3) OR (s > s))
UPDATE t2 SET n = 32, c = c || 'l'
UPDATE t1 SET v = 9
INSERT INTO t3 (k) VALUES (24), (20)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (-1, 6, 'jdau'), (16, -7, 'l')
COMMIT
BEGIN
UPDATE t3 SET s = s || 'fyaoi' WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (33, -34, 'n'), (24, 10, 'dnamo'), (22, -15, 'rimj')
SELECT * FROM t3
SELECT * FROM t1 WHERE id * 3 < -10
DELETE FROM t1 WHERE name IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE NOT (NOT (name >= name))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'koz')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -36, 'tv')
UPDATE t3 SET s = 'bab' WHERE (s > 'bumjw') OR ((k - 1 > -23) OR ('pnaix' || s = 'msxpq'))
INSERT INTO t1 (id, v, name) VALUES (4, -22, NULL), (38, 33, 'xnaxf')
UPDATE t3 SET s = s || 'qobzg' WHERE (s >= s) AND ((k <= -1) OR (k IS NOT NULL))
DELETE FROM t1 WHERE name = name
UPDATE t1 SET v = v + 1 WHERE id + 6 < -48
UPDATE t2 SET n = 16, c = c || 'j' WHERE 47 > -12
UPDATE t3 SET s = 'iydia' WHERE (s > 'gci') AND ((s <= s) OR (s > s))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 46, NULL), (4, 5, 14, 'gdff'), (2, 2, 18, 'n')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, NULL, 'ybc'), (1, 3, NULL, 'sbjd')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t3 WHERE NOT ((k >= 19) OR (s IS NOT NULL))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 13, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 4, NULL)
SELECT v - 9 AS al0, id + 2 AS al1 FROM t1 WHERE v > -5
INSERT INTO t1 (id, v, name) VALUES (14, 1, 'uff'), (37, NULL, 'qdip')
SELECT k FROM t3 WHERE (s = s) AND ((s || 'eejf' <> 'yax') OR (k IS NULL))
SELECT 48 AS al0, c, a FROM t2 WHERE NOT ((a + 8 < -19) OR (c IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (1, 11, 'f')
UPDATE t2 SET c = 'wbozu' WHERE n <= a
SELECT s, k % 2 FROM t3 WHERE NOT ((k + 7 >= -29) AND ('kdr' <= 'djyjl'))
DELETE FROM t1 WHERE NOT (name <= name)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (39, 14, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (40, 9, 'vwt')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2 WHERE (a * 2 < -39) OR (n * 3 < 30)
UPDATE t3 SET s = 'fmqtc' WHERE k IS NOT NULL
SELECT * FROM t1 WHERE ((name >= name) AND (v % 3 < 4)) AND (('y' || name <= 'cfd') OR (v < 4))
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 3, 'cpm'), (1, 3, NULL, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 7, 'qkg'), (4, 1, -46, 'q'), (3, 1, 7, 'a')
DROP TABLE IF EXISTS t2
SELECT name, v, name FROM t1 WHERE v > -38
SELECT c, a % -3 AS al1, c FROM t2 WHERE c IS NOT NULL
DELETE FROM t3 WHERE ((k IS NOT NULL) AND (k <= 48)) OR (k + 5 > 50)
DELETE FROM t2
COMMIT
BEGIN
DELETE FROM t3 WHERE s IS NOT NULL
UPDATE t1 SET v = v + 6, name = 'akptf'
SELECT c, b FROM t2
SELECT * FROM t3 WHERE NOT (27 = 16)
UPDATE t1 SET name = 'hx', v = v % 3 WHERE name IS NULL
DELETE FROM t3 WHERE (-28 <= 37) OR ('r' <> 'ag')
SELECT * FROM t3
SELECT v, id, name FROM t1
UPDATE t1 SET name = 'al', v = v - 1 WHERE (id + 2 <= -18) OR (name || 'kp' >= 'pl')
SELECT * FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k) VALUES (21), (5)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, 'w'), (0, 4, -44, 'xfy'), (5, 3, -17, 'nbz')
SELECT a, a, b / 2 AS al2 FROM t2 WHERE NOT (c || 'znv' = 'anzn')
SELECT n + 9 AS al0, b, b FROM t2 WHERE b > 1
SELECT k + 9 AS al0, k, s FROM t3 WHERE k + 5 <> 39
UPDATE t2 SET n = n % -3, c = c || 'jorx'
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (16, 'tl')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -45, 'lar'), (1, 6, 45, 'yitn')
UPDATE t1 SET name = 'bxq', v = 36 WHERE NOT ((name < name) AND (name || 'dj' > 'atrfa'))
COMMIT
BEGIN
DELETE FROM t3 WHERE (k < -31) AND (('jglim' || s < 'u') AND (s >= s))
INSERT INTO t3 (k, s) VALUES (2, 'oveqf'), (12, 'arins'), (14, 'hm')
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (9, -31, 'ri')
UPDATE t1 SET v = 46 WHERE NOT (id - 7 = 47)
DELETE FROM t3 WHERE (NOT (k < k)) OR ((s IS NOT NULL) AND (s || 'kun' > 'aycdv'))
UPDATE t3 SET s = 'm' WHERE (NOT ('pbnr' || s <= 'hqu')) AND ((s IS NOT NULL) OR (k IS NOT NULL))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT c, b FROM t2
UPDATE t3 SET s = 'rsbu' WHERE (s = s) AND (s > 'jva')
SELECT k / 3 FROM t3 WHERE ((k < k) OR (k - 1 > 22)) OR (NOT (s <= s))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3 WHERE s <> s
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, n FROM t2 WHERE (NOT (b <= 15)) OR (NOT (c || 'z' <> 'bwdq'))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT s FROM t3 WHERE k IS NULL
UPDATE t3 SET s = 'tuhax' WHERE NOT (NOT (s > 'o'))
DELETE FROM t2
UPDATE t2 SET n = n - 7 WHERE ((c >= c) AND (a IS NULL)) AND ((a + 8 <> 40) OR (n IS NULL))
SELECT k / 3, s FROM t3 WHERE k IS NULL
UPDATE t1 SET v = v - 5 WHERE (v IS NOT NULL) AND (name IS NULL)
SELECT k - 3, k AS al1 FROM t3
INSERT INTO t3 (k) VALUES (4), (3)
COMMIT
BEGIN
SELECT * FROM t3
SELECT * FROM t1 WHERE (v = v) OR (name IS NOT NULL)
SELECT id FROM t1 WHERE (name IS NULL) OR (NOT ('u' || name > 'il'))
UPDATE t1 SET v = v % -3 WHERE id * 2 <= 39
INSERT INTO t3 (k, s) VALUES (0, 'jjucd')
SELECT c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -2, 'zvv'), (0, 0, 31, 'v'), (2, 4, -26, 'wzuy')
SELECT * FROM t3
SELECT n % 2 FROM t2 WHERE (c <> c) OR ((a * 3 <> 30) AND (c = c))
UPDATE t3 SET s = 'tgque' WHERE k % 3 > 13
DELETE FROM t3 WHERE NOT (k <> 3)
COMMIT
BEGIN
SELECT * FROM t3 WHERE (NOT (k * 3 <> 23)) AND (NOT (k <> k))
SELECT s FROM t3 WHERE s || 'svke' > 'btrv'
SELECT c, c FROM t2
UPDATE t1 SET name = name || 'mgn' WHERE 'rk' || name > 'jn'
INSERT INTO t3 (k, s) VALUES (6, 'wcfpa'), (8, 'wve'), (22, 'f')
SELECT k % 2, s, k / 3 FROM t3 WHERE ((k = k) OR (k IS NULL)) OR ((k < k) AND (s <> s))
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -21, 'gyh'), (1, 1, NULL, 'mznlc'), (0, 0, -16, 's')
SELECT * FROM t1 WHERE name = name
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (5, 'y')
UPDATE t3 SET s = 'ggg'
UPDATE t3 SET s = s || 'b' WHERE s < 'aq'
COMMIT
BEGIN
SELECT * FROM t3 WHERE k <> k
INSERT INTO t1 (id, v, name) VALUES (40, -28, 'qvjr')
UPDATE t1 SET v = v - 2, name = name || 'lvwx' WHERE name <> name
SELECT v, name, id / 3 AS al2 FROM t1 WHERE name < name
INSERT INTO t3 (k, s) VALUES (19, 'k'), (28, 'wptt'), (16, NULL)
INSERT INTO t1 (id, v, name) VALUES (34, -12, 'anuz'), (7, -38, 'mxok')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -7, NULL), (1, 0, -1, 'c')
COMMIT
DELETE FROM t3 WHERE (36 <= -26) OR ((k + 6 >= 32) OR (s || 'jx' <> 'j'))
BEGIN
UPDATE t1 SET v = v - 3, name = name || 'f'
UPDATE t2 SET n = 39 WHERE NOT (b <> -26)
SELECT -34 AS al0, id - 5 AS al1 FROM t1 WHERE NOT ((id = -20) AND (v IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (19, 'wq'), (25, 'mny'), (26, 'v')
SELECT k, k, k FROM t3 WHERE k + 4 = -21
INSERT INTO t3 (k, s) VALUES (27, 'ac'), (22, 'dnup')
COMMIT
BEGIN
UPDATE t3 SET s = s || 'am' WHERE s <> 'j'
UPDATE t1 SET name = 'pwszk', v = v + 2
SELECT v AS al0, v / 3, v / -3 FROM t1 WHERE (NOT (name IS NULL)) OR (NOT (v + 7 < 47))
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 12, 'uehbi')
INSERT INTO t1 (id, v, name) VALUES (16, 26, NULL), (13, 13, 'xcnhj'), (-3, 16, NULL)
INSERT INTO t1 (id, v, name) VALUES (8, 13, 'gz'), (9, 45, 'eh'), (11, -14, 'pm')
UPDATE t3 SET s = s || 'wbe' WHERE k * 2 > 16
SELECT id AS al0 FROM t1 WHERE ((id > v) AND (v > id)) AND ('q' || name <= 'p')
SELECT id FROM t1
SELECT v FROM t1 WHERE v IS NOT NULL
SELECT a, b - 4 AS al1 FROM t2 WHERE -8 <= 16
COMMIT
BEGIN
DELETE FROM t1 WHERE (name = name) OR ((name >= name) OR ('jz' < 'g'))
UPDATE t1 SET name = 'stoyy' WHERE ((id + 2 <> 33) AND (name >= name)) OR (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -45, 'dou'), (2, 2, -13, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -16, 'yad')
UPDATE t1 SET name = 'qutkl'
SELECT * FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 26, 'smxq')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -27, 'wsxui'), (1, 1, -18, 'mz')
SELECT k, s, k FROM t3 WHERE NOT ((k <= -15) AND (s > s))
UPDATE t1 SET v = v - 4, name = 'xds'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DROP TABLE t3
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'khtx'), (12, NULL, 'au'), (4, -40, 'x')
UPDATE t3 SET s = s || 'rzsjn' WHERE (k < 11) AND ((k > k) OR (k <> k))
UPDATE t1 SET name = name || 'mvljs' WHERE id * 3 = 32
UPDATE t3 SET s = s || 'fra'
DROP TABLE IF EXISTS t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = -35, name = name || 'yv'
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 16, 'r')
UPDATE t1 SET v = v - 2 WHERE NOT ((12 = -23) OR (id IS NOT NULL))
SELECT name FROM t1 WHERE ((name < name) OR (v IS NULL)) AND ((id IS NOT NULL) AND (id + 5 < 36))
DELETE FROM t3 WHERE ((k <= k) AND (k >= 37)) AND ('jxv' || s <> 'bk')
DELETE FROM t1 WHERE (NOT (id > id)) AND (NOT (id + 6 <= 39))
UPDATE t3 SET s = s || 'r' WHERE ((k + 1 <= 5) AND (k < 7)) AND (NOT (s IS NULL))
INSERT INTO t1 (id, v, name) VALUES (-3, -4, 's'), (31, -18, 'solh')
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE IF EXISTS t1
DELETE FROM t1 WHERE v + 5 >= -47
INSERT INTO t1 (id, v, name) VALUES (19, -11, 'ket'), (8, 37, 'tyj')
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -1, 'fhoq')
SELECT name FROM t1 WHERE id IS NULL
SELECT * FROM t2
DELETE FROM t2 WHERE ((n < -48) AND (a > b)) AND ('wpk' || c > 'jgnze')
SELECT id / 7 AS al0 FROM t1 WHERE id <= 24
ROLLBACK
BEGIN
INSERT INTO t3 (k) VALUES (15), (24)
SELECT n FROM t2 WHERE NOT ((c = 'j') AND (a <> a))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t1 SET name = name || 's', v = v - 9 WHERE (id IS NULL) OR (name <= name)
INSERT INTO t3 (k, s) VALUES (30, 'ndbg'), (6, 'q'), (27, 'soknv')
INSERT INTO t3 (k, s) VALUES (30, 'n'), (13, 'rir'), (23, 'cycst')
SELECT k, k FROM t3
COMMIT
SELECT b FROM t2 WHERE a - 4 <= 11
BEGIN
SELECT b, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (33, 36, 'lc'), (8, -34, 'ld'), (22, 40, 'lbjoh')
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (35, 47, 'xzd'), (19, -41, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -45, 'tch'), (5, 2, NULL, 'xh'), (6, 4, -2, 's')
SELECT c, n % 2 AS al1, n + 6 AS al2 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE name <> name
UPDATE t2 SET n = n % 7, c = NULL WHERE (b = -45) AND (0 = 48)
ROLLBACK
BEGIN
UPDATE t2 SET c = 'rkudx', n = n + 9
SELECT * FROM t1 WHERE name <> 'g'
UPDATE t2 SET c = 'r', n = -37 WHERE c > c
DELETE FROM t1 WHERE (('amcv' > 'fbd') OR (name IS NOT NULL)) OR ((name >= name) OR ('junzl' || name < 'kaozo'))
SELECT * FROM t2 WHERE NOT (a <= a)
UPDATE t2 SET c = c || 'urx'
DELETE FROM t2 WHERE b = n
INSERT INTO t1 (id, v, name) VALUES (23, 4, 'jx'), (34, 3, 'kc'), (16, 32, 'mq')
SELECT id FROM t1 WHERE -13 <= 26
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'fjo')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (8, -24, 'sr'), (-3, -42, 'lkdgz')
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -13, NULL)
DROP TABLE IF EXISTS t2
UPDATE t2 SET c = NULL WHERE (NOT (n = 50)) AND (a < b)
INSERT INTO t3 (k, s) VALUES (5, 'rkb'), (28, 'dwyl')
INSERT INTO t1 (id, v, name) VALUES (18, 34, 'j'), (6, 15, 'm')
SELECT c, a FROM t2 WHERE a >= b
SELECT * FROM t2 WHERE ((c <> c) AND (a = 47)) AND (b < n)
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = 'az'
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 36, 'mkgm'), (4, 6, 9, 'h'), (2, 3, -42, 'ww')
SELECT * FROM t3 WHERE k < 15
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 38, 'fh')
INSERT INTO t3 (k, s) VALUES (10, 'fjpdj'), (3, 'rxny')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = s || 'wp' WHERE 'zlwc' || s > 'nlcm'
COMMIT
UPDATE t2 SET c = c || 'ns' WHERE ((n = -40) AND (n <= 46)) OR ((n * 3 < -9) AND (n IS NULL))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE (s = s) OR (s < s)
DELETE FROM t2 WHERE n + 7 > -12
UPDATE t2 SET c = c || 't', n = -38 WHERE b IS NOT NULL
UPDATE t3 SET s = 'haz' WHERE s || 'cxxb' > 'lvf'
DELETE FROM t1 WHERE id <> v
UPDATE t3 SET s = s || 'shp' WHERE NOT ((k = 12) OR (k IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (28, 'lu')
INSERT INTO t1 (id, v, name) VALUES (8, -22, 'ygvpe')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 7, 'gfbtf')
INSERT INTO t1 (id, v, name) VALUES (23, 33, 'jdr')
INSERT INTO t3 (k, s) VALUES (3, 'y')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, 40, 'o'), (27, -34, 'tvtl')
INSERT INTO t3 (k, s) VALUES (0, 'i'), (5, 'xr')
UPDATE t2 SET n = n + 1, c = 'dui' WHERE ((c > 'etihn') AND (a - 8 <> -22)) AND ((n * 3 <> 20) AND (n IS NULL))
SELECT a AS al0, c, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (22, -38, 'rwnda'), (32, 6, NULL)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 5, 'p')
INSERT INTO t3 (k, s) VALUES (25, 'zcvus'), (25, 'c'), (7, 'j')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE s IS NOT NULL
DELETE FROM t3
UPDATE t1 SET name = 'rjmve', v = -9 WHERE name <= name
SELECT * FROM t2 WHERE NOT (NOT (b % 3 < -31))
SELECT * FROM t3
UPDATE t3 SET s = s || 'f' WHERE NOT (NOT (k = k))
SELECT a FROM t2 WHERE c >= c
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 8, 'jgemq'), (5, 5, 40, 'qe')
SELECT * FROM t1 WHERE v IS NULL
DELETE FROM t3 WHERE s >= s
UPDATE t1 SET v = -2 WHERE v >= 21
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET v = -34
UPDATE t3 SET s = s || 'rw'
DELETE FROM t2 WHERE ((b - 5 >= 25) OR (a + 2 < 39)) AND ((n > n) OR (c >= 'z'))
INSERT INTO t1 (id, v, name) VALUES (12, -28, NULL)
SELECT k % 2, k % 7, k - 7 AS al2 FROM t3 WHERE s <> s
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -41, 'o'), (0, 4, -19, 'ft')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (30, 10, 'bvg'), (10, -10, 'gqnbm')
DELETE FROM t1 WHERE NOT ((id + 3 < -10) AND (id > id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -17, 'ijc'), (4, 0, 25, 'hbx')
UPDATE t3 SET s = s || 'jz' WHERE ((k <= 44) AND (s || 'vkf' >= 'c')) OR (NOT (k > 14))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, -43, 'sdiy')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -26, 'tci'), (6, 1, 13, 'fyo')
SELECT k FROM t3 WHERE (NOT (k <> -43)) AND (s >= 'kcbav')
INSERT INTO t1 (id, v, name) VALUES (6, 17, 'p'), (19, 8, 'b'), (4, 21, 'nils')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE ((k - 7 < -33) OR (k < k)) OR ((k >= k) OR (k >= 8))
UPDATE t3 SET s = s || 'eeux' WHERE ((k > k) OR (k % 7 <= 47)) AND (('lxa' || s > 'nq') AND (k < -41))
INSERT INTO t1 (id, v, name) VALUES (36, 14, 'eob'), (12, 18, 'rqj')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -43, 'yrkic')
SELECT * FROM t2 WHERE b = b
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -8, 'sv'), (2, 5, -3, 'z')
DELETE FROM t3 WHERE k = 18
SELECT a AS al0 FROM t2 WHERE c >= c
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE s || 'msdl' <> 'joelo'
INSERT INTO t1 (id, v, name) VALUES (16, 47, 'n'), (25, 30, NULL)
UPDATE t2 SET n = n % 7, c = c || 'lbs' WHERE NOT ((c IS NULL) OR (b % -3 < 2))
SELECT name, id AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -21, 'duex')
DELETE FROM t3 WHERE ((s || 'cajx' > 'nnocm') AND (k * 3 >= 21)) OR (s = s)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, c, n AS al2 FROM t2 WHERE (NOT (c > 'fs')) OR (n > -4)
INSERT INTO t1 (id, v, name) VALUES (5, -49, 'i'), (-5, 7, 'fdl')
SELECT id + 3 FROM t1 WHERE 45 < -3
INSERT INTO t1 (id, v, name) VALUES (4, 16, 'ys')
UPDATE t2 SET n = n % 3, c = c || 'zt' WHERE ((c <= c) OR (c < c)) OR ('il' > 'b')
UPDATE t2 SET c = c || 'vgdn' WHERE c >= 'dk'
UPDATE t3 SET s = 'oeswg'
INSERT INTO t3 (k, s) VALUES (20, 'wvht'), (29, 'mkw')
UPDATE t2 SET n = n - 8, c = 'ubcw' WHERE (a < b) OR ('hhpo' = 'gadku')
COMMIT
BEGIN
UPDATE t2 SET c = 'm' WHERE c IS NOT NULL
UPDATE t3 SET s = 'hddd'
SELECT k / -3, k, k FROM t3
SELECT s FROM t3 WHERE k = k
UPDATE t2 SET n = n % -3 WHERE (b IS NULL) AND ((b * 3 < 41) OR (b <= -21))
SELECT id, v FROM t1 WHERE name < name
UPDATE t1 SET name = name || 'euwq' WHERE (NOT (v * 2 >= 50)) AND (NOT (name || 'nssyy' <= 'ruk'))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k) VALUES (4), (11), (4)
INSERT INTO t1 (id, v, name) VALUES (-5, -27, 'yu')
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 's' WHERE s >= s
INSERT INTO t3 (k) VALUES (5)
UPDATE t2 SET c = 'ovgax', n = 43
SELECT * FROM t3 WHERE NOT ((k <> -46) AND (k < k))
SELECT id FROM t1 WHERE ((name < name) OR (name IS NULL)) OR (name IS NULL)
INSERT INTO t1 (id, v, name) VALUES (-5, -23, 'em'), (37, -14, 'cdr'), (34, -9, NULL)
INSERT INTO t3 (k) VALUES (19)
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (2), (18)
INSERT INTO t1 (id, v, name) VALUES (27, 50, 'dj'), (15, 10, 'j'), (10, 39, 'fycj')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t3 SET s = s || 'ffof' WHERE NOT (NOT (k <> k))
INSERT INTO t3 (k) VALUES (17)
SELECT * FROM t1 WHERE 'klc' <= 'uspw'
DELETE FROM t3 WHERE k < 13
SELECT * FROM t1
COMMIT
BEGIN
DELETE FROM t1 WHERE name <> 'k'
UPDATE t1 SET v = 48, name = 'epzh' WHERE ((id IS NOT NULL) OR (id IS NULL)) OR (NOT (v + 8 < -47))
INSERT INTO t1 (id, v, name) VALUES (37, 45, 'sbl'), (5, -6, 'o'), (32, NULL, 'roac')
DELETE FROM t1 WHERE NOT (NOT (v >= id))
UPDATE t1 SET name = name || 'odp' WHERE ((25 = -33) OR (name < name)) OR ((v > 28) AND (v IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 36, NULL), (0, 1, 3, 'yomy')
SELECT s, k, k + 3 FROM t3
INSERT INTO t3 (k, s) VALUES (13, 'gslxx')
UPDATE t3 SET s = s || 'twy' WHERE k * 3 <> 8
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 44, 'im'), (2, 0, 20, 'vn')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'koukk'), (26, 'c')
SELECT c, c, a % 3 FROM t2
SELECT name, id + 7 FROM t1 WHERE name > name
INSERT INTO t1 (id, v, name) VALUES (12, -12, 'cc')
UPDATE t3 SET s = s || 'jicoa' WHERE (k <> -42) AND ((s IS NOT NULL) OR (s < s))
INSERT INTO t3 (k, s) VALUES (17, 'hvm'), (23, 'dynl')
INSERT INTO t1 (id, v, name) VALUES (24, -17, 'ea'), (10, 3, 'ja')
SELECT * FROM t3 WHERE (NOT (s IS NOT NULL)) OR (NOT (k = k))
INSERT INTO t1 (id, v, name) VALUES (36, -41, 'wovj'), (19, -50, 'g'), (-1, 34, 'a')
INSERT INTO t1 (id, v, name) VALUES (17, -13, 'ntvl')
SELECT k AS al0, k FROM t3
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 14, NULL)
UPDATE t3 SET s = 'f'
UPDATE t3 SET s = 'ndc' WHERE ((k + 8 = -5) AND (s = s)) OR ((s < s) AND (k - 4 <> 13))
SELECT * FROM t2
DELETE FROM t1 WHERE 'erqm' || name >= 'zq'
INSERT INTO t3 (k, s) VALUES (4, 'ceka'), (6, 'awlaq'), (18, 'dvfxi')
INSERT INTO t3 (k, s) VALUES (21, 'mqfgx')
UPDATE t2 SET n = n + 2, c = c || 'ltm' WHERE c <> c
SELECT * FROM t3 WHERE NOT (k + 6 > -9)
COMMIT
BEGIN
SELECT b AS al0, c FROM t2 WHERE (a <= b) AND (NOT (a - 7 <= 11))
INSERT INTO t1 (id, v, name) VALUES (25, 22, 'djftw'), (7, NULL, 'wkdy'), (39, 45, NULL)
UPDATE t3 SET s = s || 'm' WHERE s < 'lg'
SELECT id, -31 FROM t1 WHERE v % 2 >= 30
SELECT v AS al0, v + 8, id FROM t1
INSERT INTO t1 (id, v, name) VALUES (-4, -21, 'ue')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT name, id + 6 AS al1, id % 7 AS al2 FROM t1 WHERE name <> name
COMMIT
DELETE FROM t1 WHERE (name IS NULL) OR ((name >= name) AND (id > -22))
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -10, 'xuvbc'), (0, 0, 38, 'bp'), (6, 4, -43, NULL)
SELECT * FROM t2
BEGIN
INSERT INTO t3 (k) VALUES (26), (1)
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (40, 32, 'xwgp'), (20, 44, 'xirgh')
SELECT * FROM t2 WHERE a >= a
UPDATE t1 SET name = 'w', v = 49 WHERE ((id < v) AND (name < name)) AND (name > name)
UPDATE t3 SET s = s || 'qs' WHERE ((s < s) AND (k % 7 <= 8)) OR (s || 'exk' <> 'wipn')
COMMIT
BEGIN
UPDATE t1 SET name = 'mwxr', v = v + 2
DELETE FROM t2 WHERE (n * 3 < -12) AND (c || 'qga' > 'sq')
SELECT s FROM t3 WHERE ((s IS NULL) OR (k IS NULL)) AND (k >= k)
SELECT v - 2 AS al0, id FROM t1
SELECT n, a FROM t2 WHERE NOT (33 <> -23)
COMMIT
BEGIN
SELECT id FROM t1
UPDATE t1 SET v = v - 7 WHERE v <> v
SELECT * FROM t3 WHERE ((k > k) OR ('tec' > 'fvr')) OR (s || 'lxii' <= 'ewj')
INSERT INTO t3 (k, s) VALUES (12, NULL)
SELECT s, k / 2, k AS al2 FROM t3 WHERE ((s > 'mdrx') AND (k < k)) OR ((s = s) AND (s IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -14, 'b'), (1, 2, -33, 'tls')
INSERT INTO t1 (id, v, name) VALUES (8, -20, 'abjkm')
UPDATE t1 SET v = v % -3
SELECT c FROM t2 WHERE b + 3 > 32
INSERT INTO t3 (k, s) VALUES (15, 'bmbtx'), (6, 'zzn'), (3, 'g')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
SELECT k - 4 FROM t3 WHERE k = 36
INSERT INTO t1 (id, v, name) VALUES (39, -33, 'jwsc'), (24, 10, 'ee')
INSERT INTO t3 (k) VALUES (22)
UPDATE t1 SET v = v + 4 WHERE NOT (id IS NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = -16, c = c || 'yaipv'
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 19, 'cjw'), (0, 1, 13, 'hl')
INSERT INTO t1 (id, v, name) VALUES (20, -32, 'fx'), (38, -33, 'x')
SELECT * FROM t1 WHERE name > name
UPDATE t3 SET s = 'aasa' WHERE NOT ((k + 7 >= 28) OR (s <= 'mubt'))
SELECT id AS al0, name FROM t1 WHERE NOT ((v <= -11) OR (id >= id))
INSERT INTO t1 (id, v, name) VALUES (2, -16, 'jyw'), (28, -38, 'ajx'), (23, 43, 'jcai')
INSERT INTO t1 (id, v, name) VALUES (2, 24, 'pxm')
DELETE FROM t3 WHERE ((s IS NULL) OR (k IS NOT NULL)) AND (k >= -41)
UPDATE t3 SET s = s || 'qdvm'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 45, 'b'), (3, 0, 43, 'elr')
SELECT * FROM t2 WHERE n IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 19, 'nkhed'), (1, 5, -12, 'zqlpm')
INSERT INTO t1 (id, v, name) VALUES (14, -34, 'zlh'), (11, 26, 'p')
DELETE FROM t3
SELECT c, a, b AS al2 FROM t2 WHERE c < c
DELETE FROM t1 WHERE v >= v
UPDATE t1 SET name = 'if', v = v + 6
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, NULL, 'ydcj'), (0, 4, -7, 'qxaib'), (2, 3, 21, NULL)
INSERT INTO t1 (id, v, name) VALUES (15, -26, 's'), (26, 0, 'hvbj')
DELETE FROM t3
DELETE FROM t3
ROLLBACK
SELECT k - 3 AS al0 FROM t3 WHERE ((s = 'bjbo') OR (s IS NULL)) AND ((k IS NULL) AND ('zmi' <> 'fty'))
BEGIN
DELETE FROM t1 WHERE v <> v
UPDATE t3 SET s = s || 'xejd' WHERE ((s <= 'ubgqz') OR (s <> s)) AND ((k > k) AND (k - 3 > 10))
ROLLBACK
BEGIN
SELECT * FROM t1 WHERE (NOT ('irkgn' >= 'gtraz')) OR ((name || 'xq' <= 'fc') OR (name >= name))
UPDATE t3 SET s = 'kfqh' WHERE k * 2 <> 47
SELECT * FROM t2 WHERE (NOT (n < n)) OR ((a <> b) OR (c <= 'i'))
UPDATE t3 SET s = s || 'b' WHERE (NOT ('zillw' || s < 'gemq')) AND (k <= k)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 44, NULL), (1, 5, NULL, NULL), (0, 1, -1, 'tmykk')
SELECT b, c FROM t2 WHERE (c < c) OR (('a' < 'ltahv') AND (b IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (2, 'v'), (8, 'eekb'), (19, 'okr')
INSERT INTO t1 (id, v, name) VALUES (21, 9, 'khjf'), (7, 18, 'gxn'), (4, 45, 'ut')
DROP TABLE t2
SELECT v, name FROM t1 WHERE (NOT (id = v)) AND ((-32 = 39) OR (id <= v))
SELECT v AS al0, id, v AS al2 FROM t1
SELECT a + 9 AS al0, n AS al1, b FROM t2
UPDATE t1 SET name = 'nxse' WHERE NOT (name <= 'dzw')
INSERT INTO t1 (id, v, name) VALUES (23, -20, 'omcjm'), (22, -39, 'vkkr')
SELECT b, c FROM t2 WHERE n <> -31
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'prmqp'), (39, 1, 'bkz')
UPDATE t2 SET n = n % 2 WHERE c || 'xdci' <= 'bic'
SELECT s, k, k FROM t3
SELECT * FROM t3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (39, 29, 'azp')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (17), (4)
SELECT * FROM t3 WHERE k * 3 <> 4
DELETE FROM t3 WHERE ((k IS NULL) OR (s <= s)) OR (('xoi' || s >= 'vtr') OR (s || 'joapl' >= 'ee'))
SELECT a / -3, c, b AS al2 FROM t2 WHERE ((c = c) AND (a - 2 < -32)) OR (NOT (c >= 'es'))
INSERT INTO t3 (k) VALUES (15), (4)
INSERT INTO t3 (k, s) VALUES (7, 'lzl')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t1 WHERE (name > name) AND (NOT ('f' || name >= 'lq'))
UPDATE t2 SET c = 'ama' WHERE (NOT (c || 'vvh' <= 'whtq')) AND (c < c)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'ssu')
DELETE FROM t1
SELECT v FROM t1 WHERE (v > v) OR ((v * 2 <= -28) OR (v - 1 <= 31))
UPDATE t1 SET v = -5 WHERE NOT (('kcqg' || name >= 'ysp') OR (name <> 'gql'))
UPDATE t3 SET s = 'qhsrw' WHERE ((k IS NULL) AND (k >= 48)) AND (s > s)
UPDATE t2 SET c = 'qumvv', n = n % -3 WHERE b = b
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -25, 'j'), (5, 0, -8, 'shs')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t2 WHERE NOT ((c || 'hlei' > 'gse') AND (a - 3 <> -44))
COMMIT
UPDATE t2 SET c = 'mwr', n = n + 7 WHERE ((b >= -31) OR (a < -41)) AND (b >= -11)
BEGIN
INSERT INTO t3 (k, s) VALUES (29, 'wjjx'), (28, 'qjgv')
SELECT * FROM t3
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT -35 AS al0, b FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE s > s
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t2
SELECT * FROM t1 WHERE ((v * 3 >= 25) AND (name <> 'xpjjy')) AND (NOT (id > 1))
SELECT v FROM t1 WHERE ((name <> name) OR (name <= name)) AND ((v <= -31) OR (v - 8 > 32))
INSERT INTO t1 (id, v, name) VALUES (-4, 37, 'obkd'), (-1, 6, 'w'), (-2, -50, NULL)
UPDATE t3 SET s = 'vbmr' WHERE (NOT (k > k)) AND ('yl' || s > 'ureky')
UPDATE t1 SET v = v + 4, name = name || 'ou'
UPDATE t3 SET s = s || 'g' WHERE s = s
UPDATE t2 SET n = -20, c = c || 'gqgd' WHERE (c IS NOT NULL) AND ((b IS NULL) OR ('ewg' || c < 'g'))
INSERT INTO t1 (id, v, name) VALUES (13, -25, 'jvdeh'), (36, 40, 'i'), (-5, 49, NULL)
UPDATE t2 SET c = c || 'eanyu', n = -15
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE (v <= -21) AND ((46 = 23) AND (name <= name))
DELETE FROM t3 WHERE s > 'zv'
COMMIT
BEGIN
UPDATE t3 SET s = s || 'lcx' WHERE ((k IS NOT NULL) OR (k - 3 < -46)) AND ((k * 2 > 38) OR (k IS NOT NULL))
SELECT * FROM t2
SELECT s, s FROM t3
UPDATE t1 SET v = v + 3, name = 'zo' WHERE NOT (v + 8 > 10)
SELECT name, name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 18, 'lnd'), (6, 3, 12, NULL), (3, 4, -37, 'lqi')
SELECT b FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'e'
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -40, 'ezq')
SELECT n, a + 9, a FROM t2
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (0, 'ye'), (11, 'p'), (0, 'paoos')
INSERT INTO t1 (id, v, name) VALUES (20, NULL, 'jdpmr'), (5, 49, 'hif'), (31, NULL, 'zwdu')
UPDATE t1 SET name = name || 'w'
UPDATE t2 SET c = c || 'hhty', n = 36
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t1 WHERE (NOT (name <= name)) OR ((id > id) AND (id <= -40))
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'z'), (4, 1, -42, NULL), (5, 6, NULL, 'ie')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t3 SET s = s || 'k' WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 27, 'og')
UPDATE t2 SET n = n + 6
SELECT * FROM t2
UPDATE t2 SET c = 'kjj' WHERE n % -3 > -19
SELECT c, b, n FROM t2 WHERE ((a < a) OR (b = n)) OR ((n % 2 > -22) AND (b <= b))
SELECT * FROM t2 WHERE c >= c
SELECT * FROM t3 WHERE NOT ((k - 8 = 47) OR (k >= k))
SELECT c, 31 AS al1 FROM t2
UPDATE t3 SET s = 'jzhh' WHERE NOT ((k IS NULL) OR (k > 24))
UPDATE t1 SET v = 31, name = name || 'jz' WHERE (name < name) OR (v + 3 <= -41)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
DELETE FROM t3 WHERE (NOT (k <> k)) OR ((s || 'mvfpj' = 'b') OR (k - 7 <> -22))
UPDATE t2 SET c = c || 'qonis', n = n % 7 WHERE ((a >= a) OR (n = b)) AND (('efpwx' || c = 'll') AND ('clvc' || c > 'nv'))
UPDATE t2 SET c = c || 'wa', n = n + 4 WHERE ((b = b) AND (b > 1)) AND (NOT (a < a))
DELETE FROM t3
COMMIT
BEGIN
DELETE FROM t1 WHERE name || 'c' <= 'vqt'
SELECT a, n AS al1 FROM t2 WHERE (c = c) OR ((c <= c) OR (c IS NULL))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT b, a FROM t2 WHERE ((n IS NULL) AND (c <> c)) OR ((n <= a) OR (c <= c))
UPDATE t2 SET n = n - 8, c = 'u'
DELETE FROM t3 WHERE ((k <= k) AND (k IS NOT NULL)) OR ((k IS NOT NULL) AND (s || 'udm' < 'rdzfq'))
INSERT INTO t3 (k, s) VALUES (26, 'zlbvs'), (17, 'e'), (6, 'fbm')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 18, 'zx')
UPDATE t2 SET n = n + 6
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT b, a + 1, c FROM t2 WHERE ((c <> c) AND (c < c)) OR ((b * 2 > 47) OR (a >= -37))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'y' WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (22, 27, 'jv')
SELECT k, k, k FROM t3 WHERE k + 9 <= -23
SELECT v FROM t1 WHERE ((name >= name) AND (name >= name)) OR (id > v)
SELECT k, k, s FROM t3
ROLLBACK
BEGIN
UPDATE t1 SET name = name || 'l', v = -14 WHERE ((v = -36) AND (name >= name)) OR (NOT (v + 9 = 19))
SELECT * FROM t2 WHERE NOT (NOT (b + 1 >= 47))
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (7, NULL), (25, 'fnejq')
UPDATE t2 SET c = c || 'oi' WHERE 'zszvp' > 'trqy'
DELETE FROM t2
UPDATE t3 SET s = s || 'clxf' WHERE NOT (NOT (k <= k))
UPDATE t2 SET n = n % 2, c = 'fww' WHERE ((b + 7 <> -2) AND (a <= -20)) OR (b >= 22)
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -24, 'mj'), (1, 1, -40, 'ljgm'), (1, 1, 15, 'nkvq')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE NOT (b * 3 <= -1)
UPDATE t1 SET v = 0 WHERE NOT ((id - 8 <= 45) AND (name < name))
INSERT INTO t1 (id, v, name) VALUES (38, 41, 'j'), (39, -28, 'd')
INSERT INTO t3 (k) VALUES (5)
DELETE FROM t1 WHERE (id IS NULL) AND (NOT (-22 <= 47))
DELETE FROM t2
SELECT a FROM t2 WHERE ((c = c) OR (c < c)) AND ((n % -3 <= 49) OR (a <= -13))
UPDATE t2 SET n = -1, c = 'jea' WHERE NOT (c IS NULL)
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'dgzm'), (39, -2, 'pi'), (27, 9, 'd')
DROP TABLE IF EXISTS t2
SELECT v AS al0, id % 2 AS al1, name FROM t1 WHERE v IS NULL
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
BEGIN
SELECT n + 5 FROM t2 WHERE NOT ((n <= -47) AND (b + 5 >= 32))
UPDATE t1 SET v = 34 WHERE 'r' || name >= 'yzp'
SELECT * FROM t1 WHERE NOT (id IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (37, -3, 'ig'), (12, -26, 'asv')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 13, 'e'), (6, 2, -24, 'm'), (4, 0, -48, 'njs')
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE NOT (NOT (name <> name))
INSERT INTO t1 (id, v, name) VALUES (7, 41, 'zn')
DELETE FROM t2 WHERE c >= c
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k) VALUES (1), (27)
SELECT v, id % 2 AS al1, id + 3 FROM t1 WHERE NOT (v + 7 < -29)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, b AS al1, n + 4 FROM t2 WHERE (b + 4 >= -34) AND ('w' || c > 'exar')
COMMIT
INSERT INTO t3 (k, s) VALUES (5, 'itvv')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE name IS NULL
DELETE FROM t1
UPDATE t2 SET n = -39 WHERE (n % 7 = 21) AND (NOT (a <= b))
COMMIT
BEGIN
SELECT n + 2 FROM t2 WHERE 'yyko' < 'hbxjz'
DELETE FROM t3 WHERE s || 'm' <> 'srr'
UPDATE t1 SET v = v - 3, name = name || 'os'
UPDATE t3 SET s = 'c' WHERE NOT ('cfrf' <= 'dk')
UPDATE t2 SET c = c || 'qrgb', n = n + 1 WHERE ((c <> c) AND (c = 'mjcj')) AND (NOT (c = 'sz'))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, NULL, NULL), (3, 1, -28, 'k'), (0, 3, -17, 'yxbar')
INSERT INTO t1 (id, v, name) VALUES (17, 32, 'avdn'), (27, -44, 'wys')
SELECT k AS al0, k AS al1, k + 6 FROM t3 WHERE NOT (k = k)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -13, 'cpw')
UPDATE t1 SET name = name || 'rvu' WHERE 28 <> 8
SELECT name, id FROM t1 WHERE ((name < 'bjyjq') AND (id IS NULL)) OR ((v < v) AND (name <= name))
SELECT * FROM t2 WHERE 'ygin' <= 'dziy'
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 39, 'ypcf')
SELECT * FROM t1 WHERE (NOT (name = name)) AND ((v IS NULL) OR (name > name))
UPDATE t3 SET s = 'w' WHERE (k <= k) OR (('pbzgb' || s > 'nolpw') AND (-26 = -46))
ROLLBACK
BEGIN
UPDATE t3 SET s = 'tg'
INSERT INTO t1 (id, v, name) VALUES (19, -29, NULL), (9, NULL, 'nzq')
UPDATE t2 SET n = -9
SELECT name, id % 2 FROM t1
DELETE FROM t1 WHERE (v IS NOT NULL) AND (id >= 29)
SELECT v + 6 AS al0 FROM t1
COMMIT
BEGIN
DROP TABLE t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET c = c || 'zs'
SELECT k, k % 7, k / -3 AS al2 FROM t3
SELECT * FROM t3
COMMIT
DELETE FROM t1 WHERE (v <> 15) OR ((id + 2 = -6) AND (v < id))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id - 9 FROM t1 WHERE id + 9 >= 16
SELECT k % 3 AS al0 FROM t3
INSERT INTO t3 (k, s) VALUES (24, 'hhwc'), (10, 'myou'), (16, NULL)
DELETE FROM t2
COMMIT
BEGIN
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, NULL, 'm'), (5, 3, NULL, 'gmo')
INSERT INTO t3 (k, s) VALUES (16, NULL)
INSERT INTO t3 (k, s) VALUES (9, 'tqt'), (17, 'e'), (28, 'b')
INSERT INTO t1 (id, v, name) VALUES (37, -21, 'zutnx'), (9, NULL, NULL)
DELETE FROM t3 WHERE 'vtesn' || s <> 'r'
UPDATE t2 SET n = n - 4, c = 'tj' WHERE a > a
UPDATE t2 SET n = n + 2 WHERE (a IS NULL) OR ('nrrba' || c > 'ebw')
SELECT * FROM t3 WHERE (s <= s) OR ((s = s) OR (s || 'jk' <= 'lick'))
UPDATE t3 SET s = s || 'bdn' WHERE NOT (NOT (s IS NULL))
COMMIT
BEGIN
SELECT * FROM t2 WHERE b % 3 > -50
SELECT b, a AS al1 FROM t2 WHERE ((b > n) OR (n <> -19)) AND (NOT (c IS NULL))
ROLLBACK
SELECT id % -3 AS al0, id FROM t1
BEGIN
SELECT n FROM t2
UPDATE t2 SET c = c || 'c' WHERE a >= -39
SELECT a / 7, b FROM t2 WHERE ((c IS NOT NULL) OR (c IS NULL)) AND (c IS NULL)
INSERT INTO t3 (k, s) VALUES (20, 'mg')
INSERT INTO t3 (k, s) VALUES (8, 'jgs')
DELETE FROM t1 WHERE name < 'iow'
DROP TABLE IF EXISTS t3
INSERT INTO t1 (id, v, name) VALUES (-5, -5, 'jkxd'), (11, NULL, 'iqwh'), (35, -30, 'f')
SELECT k AS al0, k, s FROM t3
SELECT * FROM t3 WHERE (NOT (s = s)) AND (('rjzk' > 'hna') AND (s < s))
DELETE FROM t2 WHERE (c IS NULL) OR (('rqlu' || c <> 'hpkmo') AND (5 <= -29))
INSERT INTO t3 (k, s) VALUES (12, 'awh'), (9, 'exup')
ROLLBACK
BEGIN
UPDATE t3 SET s = 'wxb'
INSERT INTO t1 (id, v, name) VALUES (22, -4, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, NULL, NULL), (3, 0, 32, 'tawi'), (2, 3, -37, 'bim')
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -16, 'heec'), (0, 2, -42, 'tz')
SELECT a AS al0, a FROM t2 WHERE b IS NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT b + 4, c, b FROM t2 WHERE (n + 3 <= -42) AND (('b' || c < 'hsho') AND (a <> n))
SELECT a % 3 AS al0, b - 2 FROM t2 WHERE c IS NULL
UPDATE t2 SET n = n % 3
UPDATE t3 SET s = s || 'mq'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 3, 'al'), (2, 1, NULL, 'h'), (2, 0, -37, 'vmzv')
SELECT s, k, k / 7 AS al2 FROM t3 WHERE (k - 6 >= -3) AND (s = s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 19, 'ucoj')
INSERT INTO t1 (id, v, name) VALUES (23, -9, 'myftk'), (1, -15, 'z')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3
UPDATE t1 SET name = NULL, v = v % 2 WHERE ((name IS NOT NULL) AND (id + 4 <> 1)) OR (name < name)
INSERT INTO t3 (k, s) VALUES (0, 'jpq')
UPDATE t2 SET n = n % -3 WHERE ((c < c) OR (c IS NULL)) AND (a <> b)
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (4, -36, 'lv'), (29, -20, 'v')
SELECT name, id FROM t1 WHERE NOT ((id * 3 <> -34) AND (v >= v))
SELECT k FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, -7, 'r'), (11, 12, NULL)
DELETE FROM t3 WHERE (k + 1 <= -13) AND (s IS NULL)
INSERT INTO t1 (id, v, name) VALUES (12, 26, NULL), (35, -25, 'mnn')
UPDATE t3 SET s = 'cvhmu' WHERE (NOT (k >= 8)) AND (k % 2 >= 18)
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -23, 'e'), (0, 4, -23, NULL)
SELECT v, v FROM t1 WHERE 'fj' || name = 'c'
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (-1, -49, 'aix')
DELETE FROM t3
COMMIT
SELECT n AS al0, 34, c FROM t2 WHERE c IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 37, 'c')
SELECT name, id + 2 AS al1, v FROM t1 WHERE ((name <> name) OR (v <> 12)) OR (id + 5 > -15)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = 'jhbo' WHERE k > k
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET v = v + 8 WHERE name > name
UPDATE t2 SET n = n + 7, c = 'nljae'
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -26, 'ogv')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -25, NULL)
INSERT INTO t3 (k, s) VALUES (23, 'kfujs')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k AS al0 FROM t3 WHERE (NOT (s >= s)) OR ((k % 3 < -33) OR (s <= s))
UPDATE t3 SET s = s || 'hx' WHERE k IS NULL
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -12, 'z')
DELETE FROM t1
BEGIN
INSERT INTO t3 (k, s) VALUES (3, 'no'), (28, NULL), (15, NULL)
UPDATE t2 SET n = n - 1, c = NULL
DROP TABLE IF EXISTS t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, -29, 'fgz'), (-4, 24, 'gfvy')
SELECT b AS al0, a FROM t2 WHERE (NOT (c IS NOT NULL)) OR ((c = c) AND (c > 'h'))
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 35, 'bxj')
SELECT -39 AS al0, k % 7, k FROM t3
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'f'), (29, 38, 'lojbu')
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (3, NULL)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 34, 'tci'), (2, 2, 32, NULL)
INSERT INTO t3 (k, s) VALUES (6, 'ta'), (3, 'ucs'), (3, NULL)
COMMIT
BEGIN
SELECT * FROM t3 WHERE s <= 'ggfv'
SELECT k FROM t3
UPDATE t3 SET s = s || 'da' WHERE (k <= k) AND (k % 3 < 14)
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (10)
DELETE FROM t1
DELETE FROM t1 WHERE NOT (('xqqw' || name >= 'lobnp') OR ('eur' || name <= 'n'))
INSERT INTO t1 (id, v, name) VALUES (0, -31, 'fox')
DELETE FROM t3 WHERE k = 21
INSERT INTO t1 (id, v, name) VALUES (33, 19, 'fvjl'), (37, 35, NULL), (19, 16, 'fqn')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'a'), (2, 1, -36, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -15, NULL)
UPDATE t3 SET s = 'xgol'
UPDATE t1 SET name = 'xbdp', v = -29
INSERT INTO t3 (k, s) VALUES (0, 'i')
UPDATE t2 SET c = c || 'ikj' WHERE n > 0
SELECT name, v, id FROM t1
COMMIT
BEGIN
SELECT v AS al0 FROM t1 WHERE name = name
SELECT n AS al0, a, b FROM t2 WHERE b IS NOT NULL
DELETE FROM t1 WHERE NOT ((name = name) OR (v + 7 <> 0))
UPDATE t1 SET v = -12 WHERE name IS NOT NULL
UPDATE t2 SET n = n - 1 WHERE (c < c) AND (NOT (c IS NOT NULL))
SELECT n, a + 8 AS al1 FROM t2 WHERE (a <= 42) AND ('rhn' || c > 'llmnt')
INSERT INTO t1 (id, v, name) VALUES (26, -21, 'pikk'), (26, -4, NULL)
SELECT * FROM t1 WHERE name IS NOT NULL
COMMIT
BEGIN
SELECT k - 3, k, k + 7 AS al2 FROM t3
COMMIT
BEGIN
SELECT c FROM t2 WHERE NOT (NOT (c IS NULL))
UPDATE t3 SET s = 'qitu' WHERE k * 2 <= -35
DROP TABLE IF EXISTS t3
UPDATE t2 SET c = 'qidiu'
SELECT a, a, c FROM t2
DELETE FROM t1 WHERE ((name IS NULL) AND (name = name)) OR (id = -36)
SELECT k AS al0, s, k AS al2 FROM t3
DELETE FROM t3 WHERE 'vfdae' <> 'qggal'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 35, 'pyre')
DELETE FROM t3 WHERE NOT (s = s)
BEGIN
SELECT 49, k AS al1 FROM t3 WHERE (NOT (k >= 21)) OR (k % -3 < -27)
DELETE FROM t3 WHERE ((k + 9 <= -48) OR (k IS NOT NULL)) OR (NOT (k > -37))
SELECT name, v FROM t1
UPDATE t2 SET c = 'ftra'
UPDATE t1 SET name = 'emp' WHERE (name >= name) AND ((name <> name) OR (name = name))
UPDATE t1 SET name = name || 'srlvh' WHERE (id IS NOT NULL) AND ((-21 >= -41) OR (name <> name))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT k, s, s FROM t3 WHERE NOT ((k = k) AND (s > s))
DELETE FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE k * 3 = -19
SELECT k, s FROM t3 WHERE (NOT (k <= 1)) OR ((k * 3 < -28) AND (k * 3 = -30))
UPDATE t2 SET n = n - 1, c = 'f' WHERE (b - 9 <= 27) AND (NOT (c IS NOT NULL))
DROP TABLE IF EXISTS t3
DELETE FROM t1 WHERE NOT ((name < 'fecxp') OR (name <> name))
SELECT k, k, s FROM t3 WHERE NOT (s <= s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 49, 'ge'), (3, 2, 39, 'vriog'), (0, 5, 44, 'ceyn')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (21, 'nhcgy'), (11, 'azwgh')
SELECT n, -7 AS al1 FROM t2
SELECT -13 AS al0, v AS al1, name FROM t1 WHERE 'x' || name >= 'aqdfk'
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (12, NULL)
DELETE FROM t1 WHERE v = v
SELECT * FROM t2 WHERE c = c
INSERT INTO t1 (id, v, name) VALUES (37, 26, NULL), (22, NULL, 'z')
UPDATE t3 SET s = 'yi'
DELETE FROM t1 WHERE -44 = 23
SELECT s FROM t3 WHERE (45 > -24) OR (k < 43)
DELETE FROM t1 WHERE ((v - 3 > -41) AND (id <> -16)) OR ((name <= name) OR (name IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 1, 'f')
INSERT INTO t3 (k, s) VALUES (12, 'wql'), (2, 'rvpno')
SELECT c, a + 7 FROM t2 WHERE ((n - 4 > -5) OR (b IS NULL)) OR (NOT (b * 3 < -24))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = c || 'qd' WHERE (c || 'yoc' = 'bony') OR ((b <> n) AND (a + 4 >= 36))
DELETE FROM t3
UPDATE t1 SET name = 'l', v = -37 WHERE v < 37
UPDATE t1 SET name = 'zeeg', v = v - 1 WHERE name >= name
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 41, 'thob')
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (37, NULL, 'rpgan'), (5, NULL, 'lyrds'), (-2, -32, 'g')
UPDATE t2 SET n = n - 9, c = 'me' WHERE (n IS NULL) AND (NOT (n + 4 < 3))
UPDATE t3 SET s = s || 'xrpz' WHERE k <= k
DELETE FROM t2 WHERE (a > n) AND (NOT (c >= 'rho'))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, NULL, NULL), (-1, -28, 'hpnp'), (27, 11, 'rxmj')
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -32, NULL), (2, 4, -30, 'drqrj'), (4, 0, -48, 'h')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -13, 'iyc'), (5, 0, NULL, 'vgj'), (3, 5, 13, NULL)
SELECT s, k % 7 AS al1 FROM t3 WHERE ((s > s) OR (k + 1 <= 6)) OR (s IS NULL)
DELETE FROM t1 WHERE NOT ((name >= name) AND (id = id))
SELECT * FROM t3 WHERE k > k
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE t1
COMMIT
BEGIN
UPDATE t1 SET name = name || 'la', v = v - 9 WHERE name IS NULL
SELECT n AS al0, b, b FROM t2 WHERE ((c || 'dkm' < 'mv') OR (c IS NULL)) OR (n > b)
SELECT name, v AS al1 FROM t1 WHERE (name >= name) AND (NOT ('psb' <= 'ubpnn'))
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t3 WHERE 'jkl' || s > 'rnv'
SELECT c FROM t2 WHERE n * 3 > 31
SELECT * FROM t2 WHERE a > n
DELETE FROM t2 WHERE (a > a) OR (a >= -14)
SELECT s FROM t3
INSERT INTO t3 (k, s) VALUES (22, 'ermgf'), (14, 'iga'), (11, 'fje')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (22, 2, 'f')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT v AS al0, v + 3 AS al1, v FROM t1 WHERE -7 < 45
DROP TABLE IF EXISTS t2
SELECT n AS al0 FROM t2 WHERE c || 'gkhqx' < 'jt'
DELETE FROM t3 WHERE ((k % 2 <= -45) OR ('nwz' || s <= 'g')) AND ((s || 'j' <> 'q') OR (k >= k))
UPDATE t1 SET name = 'vmdz', v = -23 WHERE v < -4
SELECT n, n / 7, c FROM t2 WHERE a >= n
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, NULL, 'ssmvq'), (0, 6, 6, 'y')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (16), (18), (5)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 48, 'buoyb')
SELECT * FROM t3 WHERE NOT ((k IS NOT NULL) AND ('c' || s > 'mfvcd'))
INSERT INTO t3 (k, s) VALUES (12, 'yxzfh'), (15, 'khk'), (1, 'gn')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (17, 'ob'), (6, 'uu')
SELECT a / 2 AS al0, b - 6, a FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -28, 'rve'), (4, 4, NULL, 'inl')
UPDATE t1 SET name = 'x'
DELETE FROM t3 WHERE k <> k
INSERT INTO t1 (id, v, name) VALUES (37, -42, 'h'), (11, -1, NULL), (27, -16, NULL)
UPDATE t1 SET name = 'ehng'
UPDATE t3 SET s = 'kuw' WHERE NOT ((s <> s) OR (k + 4 = -11))
INSERT INTO t3 (k) VALUES (27), (1)
SELECT * FROM t3 WHERE NOT (k >= k)
DROP TABLE IF EXISTS t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE NOT ((n <= b) OR (c IS NULL))
UPDATE t3 SET s = 'mnrjr' WHERE k <> k
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -6, 'iz'), (2, 6, -21, NULL), (3, 3, 24, 'suytp')
INSERT INTO t1 (id, v, name) VALUES (34, -33, 'npfpa'), (23, 16, 'ph'), (22, -20, 'zpat')
INSERT INTO t3 (k, s) VALUES (11, 'hv'), (23, 'fdv')
UPDATE t2 SET n = n - 7, c = 'rgry' WHERE c >= 'f'
SELECT * FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT c, b AS al1, n FROM t2
UPDATE t3 SET s = s || 'zz' WHERE ((k IS NOT NULL) AND (k < k)) AND (k + 5 <> 49)
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 6, 'hopg')
COMMIT
BEGIN
UPDATE t3 SET s = s || 'vez' WHERE k >= -3
INSERT INTO t1 (id, v, name) VALUES (22, -32, 'd'), (2, -16, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -10, 'he'), (6, 1, -1, NULL)
UPDATE t1 SET name = 'qpm', v = v % 2
UPDATE t3 SET s = 'z' WHERE NOT (k <> 8)
SELECT id, v, id FROM t1 WHERE v % -3 <> -7
COMMIT
DELETE FROM t1 WHERE NOT (NOT (name >= name))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = n + 9, c = 'sphif' WHERE (c < 'gucld') AND ((c = c) OR (n - 8 >= -16))
SELECT * FROM t3 WHERE NOT (NOT (k % -3 > 18))
ROLLBACK
BEGIN
UPDATE t2 SET n = -15, c = 'todd' WHERE (n * 2 <> -47) AND ((a - 1 > -43) AND (n <= n))
UPDATE t3 SET s = 'itmt' WHERE k <> -38
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE s || 'xjkqa' = 'tbpmx'
INSERT INTO t1 (id, v, name) VALUES (32, -45, 'w'), (19, 41, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -12, 'sz'), (5, 0, NULL, 'fr'), (6, 1, -23, 'eruzf')
UPDATE t3 SET s = s || 'us' WHERE k >= -17
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'lg')
DROP TABLE t3
SELECT s, k + 5 FROM t3 WHERE NOT (k IS NULL)
INSERT INTO t1 (id, v, name) VALUES (4, -5, NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -28, 'hjv'), (5, 6, -38, 'vr'), (2, 2, -43, 'ba')
SELECT * FROM t1 WHERE ((id > v) OR ('lxc' >= 'fufq')) AND (id * 3 < -19)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (20, NULL), (27, 'tfl'), (23, 'jwl')
DELETE FROM t3 WHERE ((k < k) OR (s <> s)) OR ((s = s) OR (k <= k))
UPDATE t3 SET s = s || 'eue' WHERE s >= 'kt'
DROP TABLE t3
DELETE FROM t2 WHERE (c IS NOT NULL) AND (a <= n)
UPDATE t2 SET n = n + 2, c = 'oe' WHERE ('bcj' = 'z') OR (c || 's' < 'cmhb')
UPDATE t2 SET n = n + 6, c = 'po' WHERE NOT (b + 6 = 2)
UPDATE t2 SET c = c || 'rqkbu', n = n + 8 WHERE NOT (c IS NOT NULL)
DROP TABLE IF EXISTS t2
UPDATE t3 SET s = s || 'qn' WHERE ((k % 3 = 9) AND (k = k)) AND (k - 3 <= -41)
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, NULL, NULL), (3, 3, 29, 'zzute')
INSERT INTO t3 (k, s) VALUES (2, 'fsvv'), (16, 'nkn'), (30, 'q')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a - 9, n + 7 AS al1, a FROM t2 WHERE NOT (NOT (n > 3))
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -30, 'gdbw'), (5, 6, 4, 'grfyq')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -37, 'unqj'), (1, 2, 11, 'fpfo'), (6, 0, NULL, 'vcwtb')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'rup')
SELECT * FROM t3
SELECT k AS al0, k AS al1, k FROM t3 WHERE NOT (k <> 42)
UPDATE t3 SET s = s || 'edxxi' WHERE s = 'gh'
INSERT INTO t3 (k, s) VALUES (3, 's')
SELECT s FROM t3
INSERT INTO t3 (k, s) VALUES (4, 'jpy')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'ko'), (1, 4, -28, 'yfdt')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -2, NULL)
SELECT a + 2, a, c FROM t2 WHERE NOT (NOT (-15 >= 43))
SELECT n FROM t2 WHERE NOT (NOT (c = c))
SELECT n, c FROM t2 WHERE b >= n
SELECT n + 6, b AS al1 FROM t2
UPDATE t1 SET v = v - 2
DELETE FROM t1 WHERE name >= name
UPDATE t2 SET n = -16, c = NULL
COMMIT
BEGIN
SELECT s FROM t3
UPDATE t1 SET name = 'ya', v = v + 7 WHERE id + 1 <> 41
INSERT INTO t3 (k, s) VALUES (18, 'bq'), (8, 'cx')
INSERT INTO t3 (k) VALUES (27), (15)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (32, -4, 'aeltx'), (8, 1, NULL)
ROLLBACK
BEGIN
DELETE FROM t3 WHERE s > s
DELETE FROM t2
COMMIT
UPDATE t1 SET v = v - 4, name = name || 'fg' WHERE ((name = 'a') OR (30 <> -44)) AND (id - 7 = -39)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (8, 'qy'), (9, 'i'), (13, 'mvvf')
INSERT INTO t3 (k, s) VALUES (24, 'ywr'), (24, 'cqtm')
SELECT n % 2 AS al0 FROM t2 WHERE a < a
INSERT INTO t3 (k, s) VALUES (0, 'gfl'), (11, 'xgj'), (20, 'loslu')
SELECT name FROM t1 WHERE ((v * 3 <= 19) AND (name IS NULL)) AND (name IS NULL)
DELETE FROM t2 WHERE n <> a
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (20, NULL), (12, 'ml')
UPDATE t1 SET v = v % -3, name = name || 'rq'
SELECT s, k + 3 AS al1, k FROM t3 WHERE s = 'smge'
INSERT INTO t3 (k, s) VALUES (11, 'tq'), (17, 'xi'), (27, 'p')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t1 WHERE ((id % -3 >= 3) OR (v IS NULL)) OR (name || 'oitk' <> 'ivraf')
SELECT a, n / 2, c FROM t2 WHERE (n < n) AND ((a % 3 <> -10) AND ('gjel' || c = 'dq'))
SELECT a FROM t2 WHERE ((b >= a) OR (a > 2)) AND (('p' || c <> 'arad') OR (c >= c))
SELECT * FROM t1 WHERE v >= 33
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, NULL, NULL), (5, 6, -44, 'cqzyl')
INSERT INTO t1 (id, v, name) VALUES (1, NULL, 'zovh'), (12, -18, 'oi')
INSERT INTO t1 (id, v, name) VALUES (0, 37, 'irj'), (8, 38, 'ei'), (23, -40, 'un')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -20, 'mnr'), (3, 1, -24, 'ohdc'), (4, 4, 21, 'udt')
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (39, -8, 'edj')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -28, 'ra'), (2, 6, -20, 'pbl'), (5, 6, 44, NULL)
BEGIN
DELETE FROM t1 WHERE (name IS NULL) AND ((v <> 3) OR (name >= name))
COMMIT
SELECT s, k, k + 3 AS al2 FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'xemxg' WHERE n IS NULL
INSERT INTO t3 (k) VALUES (5), (12), (0)
SELECT v + 4 AS al0, name, name FROM t1 WHERE name = name
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, NULL, 'mlrd')
SELECT v % -3 AS al0, v AS al1 FROM t1 WHERE 'lv' >= 'vsoad'
DELETE FROM t1 WHERE NOT ((name <> name) OR (v < 9))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2
UPDATE t2 SET c = 's', n = -50 WHERE a = b
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'zwhln')
INSERT INTO t3 (k, s) VALUES (15, 'jdl'), (4, 'tuc'), (6, 'kb')
INSERT INTO t3 (k, s) VALUES (12, NULL), (24, 'aamo'), (16, 'u')
SELECT id + 9 AS al0 FROM t1 WHERE (v IS NULL) AND ((v + 3 <> -30) AND (id > -44))
SELECT a, a AS al1, n % 2 FROM t2 WHERE n + 4 = -6
INSERT INTO t3 (k, s) VALUES (3, 'xwfwy')
INSERT INTO t3 (k, s) VALUES (6, 'w'), (26, 's'), (6, 'd')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (24, 27, 'zvu')
UPDATE t3 SET s = 'skvce' WHERE k > -17
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -23, 'n'), (5, 4, -3, 'bil')
INSERT INTO t3 (k, s) VALUES (10, 'fjg')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -12, 't'), (5, 3, 31, 'e'), (3, 5, -11, 'to')
SELECT * FROM t2 WHERE NOT (c = c)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -42, NULL)
SELECT b FROM t2 WHERE ((b IS NULL) OR (b - 9 <= 6)) AND ((b + 7 <> -33) OR (c < 'gc'))
SELECT c, a FROM t2
SELECT * FROM t3
COMMIT
BEGIN
SELECT c, n, c FROM t2
SELECT name, id % 7, v FROM t1 WHERE id < -32
SELECT a / 7 AS al0, c FROM t2 WHERE c >= 'tzw'
DROP TABLE t2
SELECT * FROM t2 WHERE ((a <> 41) AND (c >= c)) AND ((c IS NULL) OR (b * 2 <> -10))
UPDATE t2 SET n = -15 WHERE ((a <> 2) OR (a IS NULL)) OR (NOT (n >= 41))
COMMIT
BEGIN
DROP TABLE IF EXISTS t2
UPDATE t1 SET name = name || 'jl', v = v + 8
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET n = n % -3 WHERE ((n - 3 = 7) OR (c IS NOT NULL)) AND (NOT (c > c))
SELECT * FROM t2 WHERE c || 'qr' = 'pf'
UPDATE t3 SET s = s || 'ru' WHERE k <> 5
SELECT id, v AS al1 FROM t1 WHERE ((v - 4 = -31) OR (id <= v)) OR ((id >= -27) OR (id <= -4))
INSERT INTO t3 (k, s) VALUES (18, 'ib'), (10, 'rbev'), (14, 'q')
UPDATE t3 SET s = s || 'xfx' WHERE NOT (NOT (k IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (1, -24, 'av')
SELECT * FROM t2 WHERE 'wtw' || c <> 'ob'
SELECT b + 3 AS al0 FROM t2 WHERE c || 'd' <> 'dl'
DELETE FROM t2
SELECT s, s FROM t3 WHERE (s < 'k') AND ((s IS NULL) AND (k <= -36))
DELETE FROM t3
SELECT id, name, id FROM t1 WHERE 'awz' || name <= 'qqrhy'
INSERT INTO t1 (id, v, name) VALUES (23, -19, 'vrwy')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = 48, name = name || 'tz' WHERE id + 7 < 43
COMMIT
BEGIN
DELETE FROM t1 WHERE id % -3 <= 12
INSERT INTO t3 (k, s) VALUES (7, 'kh'), (9, 'k')
SELECT k AS al0, k FROM t3
SELECT v, name, id FROM t1 WHERE v < -16
INSERT INTO t3 (k, s) VALUES (11, NULL), (27, 'r')
COMMIT
BEGIN
SELECT * FROM t1
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (29, 4, 'cds')
UPDATE t3 SET s = 'bfs' WHERE (NOT (k <= k)) OR (k = -44)
UPDATE t1 SET name = 'eemp', v = v + 5 WHERE name IS NULL
SELECT k + 4, k, s FROM t3
SELECT * FROM t1 WHERE name > name
INSERT INTO t3 (k, s) VALUES (0, 'qvv'), (19, 'jxoe'), (17, 'k')
INSERT INTO t3 (k) VALUES (22), (15)
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -27, 'vco'), (3, 3, 10, 'azzx')
UPDATE t1 SET v = v - 9, name = name || 'jqza' WHERE (NOT (v <= id)) OR (id + 7 >= 32)
UPDATE t2 SET c = c || 'phv', n = n + 9 WHERE n <= a
COMMIT
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'ker'), (34, 10, 'xcdk'), (12, 15, 'pycs')
BEGIN
INSERT INTO t3 (k, s) VALUES (9, 'oh'), (9, 'azv'), (17, 'sfjbj')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET c = 'pou', n = n % 3 WHERE a >= -13
UPDATE t1 SET v = v - 6
DELETE FROM t2 WHERE c IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT v AS al0, name FROM t1 WHERE v % 7 < -32
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 24, 'zvcpl')
SELECT a - 2 AS al0 FROM t2 WHERE ('a' || c > 'djnah') AND (b IS NULL)
COMMIT
BEGIN
DELETE FROM t1 WHERE (name > name) AND ((name IS NULL) AND (id <= v))
UPDATE t3 SET s = s || 'mnmuv'
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 21, 'uqez'), (3, 2, -29, 'ppa')
DELETE FROM t3 WHERE k IS NOT NULL
SELECT s FROM t3 WHERE (k <> k) OR (s < s)
UPDATE t1 SET v = v % 3
SELECT s, s FROM t3 WHERE s IS NULL
SELECT c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 36, NULL), (0, 5, -9, 't')
SELECT * FROM t3 WHERE (NOT (k = 14)) OR ((s IS NULL) OR ('ns' || s <> 'v'))
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'a'), (1, 2, -23, 'q')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, NULL), (3, 6, 36, NULL), (5, 5, -2, 'ngo')
SELECT v / -3, id - 4 FROM t1 WHERE 'ujqu' = 'r'
UPDATE t3 SET s = 'gabdg' WHERE k > k
SELECT k, k, k FROM t3 WHERE NOT ((k > -45) AND (k + 8 <> -41))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, NULL, NULL), (5, 6, 44, NULL), (6, 2, -15, 'z')
COMMIT
BEGIN
SELECT v AS al0 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT s, k / -3 AS al1 FROM t3 WHERE k = 10
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, NULL, 'bh')
UPDATE t2 SET c = 'fpjr' WHERE (n IS NULL) OR ((c > c) AND (n - 6 <= -44))
UPDATE t2 SET n = n + 9, c = 'ffcxa' WHERE a <> -29
SELECT b - 7, c FROM t2 WHERE (NOT (c <= 'y')) AND ((b > -4) AND (c IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -45, 'xkgo'), (3, 4, -41, 'gdsml'), (4, 2, 44, 'kdzl')
SELECT name FROM t1
INSERT INTO t1 (id, v, name) VALUES (26, NULL, 'kaz'), (-2, 10, 'fbm')
UPDATE t2 SET n = -1 WHERE c >= c
INSERT INTO t1 (id, v, name) VALUES (29, -20, NULL), (7, -34, 'hl')
UPDATE t3 SET s = s || 'x'
ROLLBACK
SELECT k FROM t3 WHERE k <> k
SELECT * FROM t3 WHERE ((s >= s) AND ('bdc' || s <> 'vfwi')) AND ((s IS NULL) OR (s IS NOT NULL))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'p')
UPDATE t1 SET v = v + 4
DELETE FROM t1 WHERE NOT (('cqqmu' || name >= 'nwq') OR (id > v))
SELECT * FROM t3 WHERE ((k * 2 > -4) AND (k + 2 > -24)) AND (NOT (3 >= -35))
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (2), (9)
SELECT n + 3 AS al0 FROM t2
INSERT INTO t3 (k, s) VALUES (4, 'eqlvk')
SELECT b - 2 FROM t2 WHERE NOT (('qtid' = 'aol') AND (6 >= 12))
COMMIT
BEGIN
SELECT * FROM t3 WHERE 'egv' || s >= 'wzggr'
INSERT INTO t3 (k, s) VALUES (28, 'mll')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -24, 'jbuyu')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (12), (12), (2)
SELECT n / 2, c, -47 FROM t2 WHERE NOT (NOT (n % 7 < -40))
INSERT INTO t1 (id, v, name) VALUES (39, -34, NULL), (20, -31, 'srlk'), (-4, -2, 'mvpjf')
SELECT a FROM t2
UPDATE t1 SET v = 10 WHERE NOT ((name <> 'gsj') OR (v - 9 < -39))
UPDATE t2 SET c = c || 'acv' WHERE NOT (c >= c)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b + 7 AS al0, 28, a FROM t2 WHERE (c || 'kns' <> 'uqmt') AND (NOT (b + 2 < 47))
UPDATE t3 SET s = s || 'rcinr' WHERE ((s > s) AND (k % 7 <= -39)) AND ((k - 2 = -8) AND (s = s))
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 6, 'gg')
UPDATE t2 SET n = n + 9 WHERE ((c IS NULL) AND ('nudri' <= 'bdwu')) OR ((a IS NOT NULL) AND ('bw' || c <= 'las'))
SELECT id + 5 FROM t1 WHERE v < -49
UPDATE t1 SET v = v + 8 WHERE name IS NOT NULL
UPDATE t2 SET n = n - 1, c = 'lvag' WHERE ((n < -23) AND (b < b)) AND (NOT (c IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -12, 'pkulk'), (1, 6, 7, 'tdcxt')
SELECT name FROM t1 WHERE (NOT (v - 3 = 19)) AND ((name || 'vqqmu' < 'opbiy') AND (name <> name))
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -40, NULL), (0, 0, NULL, 'sng'), (3, 2, -15, 'rpze')
SELECT n % 3, a, b AS al2 FROM t2 WHERE n = -31
UPDATE t2 SET c = c || 'q', n = n % -3 WHERE -36 > -15
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'kinc' WHERE s >= s
SELECT k FROM t3 WHERE NOT (s <= s)
SELECT * FROM t3 WHERE 'kmeov' > 'humw'
INSERT INTO t1 (id, v, name) VALUES (2, -40, 'auwkr'), (0, 18, NULL)
SELECT * FROM t3 WHERE s IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (34, -19, 'xtmy'), (22, 22, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -13, 'jq'), (0, 5, 18, 'b')
SELECT k % 7, k AS al1, k FROM t3 WHERE ((k = 43) AND ('scfb' >= 'el')) AND (s = 'eqscf')
SELECT c FROM t2
INSERT INTO t1 (id, v, name) VALUES (11, 45, 'mdhok')
UPDATE t3 SET s = 'w' WHERE s IS NULL
SELECT -25 AS al0 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id, id FROM t1 WHERE ('dhp' <= 'kicys') OR (NOT (v < v))
SELECT * FROM t3 WHERE NOT (k * 3 = 46)
SELECT * FROM t1 WHERE ((id = 16) AND (39 >= 34)) AND (NOT (name = name))
DELETE FROM t3 WHERE (NOT (s = s)) AND (k < k)
SELECT c FROM t2 WHERE (NOT (c >= c)) AND (NOT (c <= 'gbglg'))
UPDATE t1 SET v = 21, name = name || 'xrw' WHERE name IS NOT NULL
INSERT INTO t3 (k, s) VALUES (13, 'k'), (16, 'x'), (8, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 30, NULL)
DELETE FROM t2 WHERE 'rp' || c > 'w'
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, 'f'), (0, 4, -47, 'ubq')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 29, 'bxsg')
INSERT INTO t3 (k, s) VALUES (3, 'hyv'), (7, 'ez')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'hcfyf', n = n - 6 WHERE (a > n) OR (NOT (a = -32))
DELETE FROM t1 WHERE v - 9 = -47
INSERT INTO t3 (k, s) VALUES (21, 'arwe'), (0, 'bih'), (6, 'qp')
INSERT INTO t1 (id, v, name) VALUES (27, 50, 'wkh'), (30, -45, 'jcyfl')
INSERT INTO t3 (k) VALUES (12), (6), (27)
SELECT s, s FROM t3 WHERE (k + 7 = -36) OR (k >= k)
SELECT k - 4, s FROM t3 WHERE k = -32
SELECT * FROM t1 WHERE id <> id
SELECT v + 1 AS al0 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, NULL, 'ts')
SELECT k AS al0, s, k AS al2 FROM t3 WHERE 35 <> -30
UPDATE t2 SET c = 'wrzgm' WHERE b - 3 = -6
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (18), (2)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -37, NULL)
UPDATE t2 SET c = 'v' WHERE ((n * 2 <= -20) OR (c || 'f' = 'awwj')) AND ((n <= b) AND (c > c))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v - 4, name = name || 'b' WHERE v * 2 = 40
UPDATE t3 SET s = 'oyvd'
SELECT k / 7 AS al0, k, k AS al2 FROM t3 WHERE k < -45
UPDATE t2 SET c = c || 'xnnu', n = n - 6 WHERE ((a <= b) OR (a = -31)) AND (NOT (-44 >= -21))
SELECT v AS al0, id FROM t1 WHERE id <= -12
INSERT INTO t1 (id, v, name) VALUES (28, -28, 'sv'), (9, -6, 'um')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, NULL, NULL), (-1, 38, 'ir'), (1, 10, 'p')
INSERT INTO t1 (id, v, name) VALUES (22, 17, 'p'), (0, 18, NULL)
DROP TABLE t1
COMMIT
SELECT a FROM t2 WHERE NOT ((b = n) OR (c > c))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 28, 'sj'), (2, 6, -18, 'vnmdc')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 27, 'q'), (4, 3, NULL, 'nzm'), (5, 1, NULL, NULL)
INSERT INTO t3 (k, s) VALUES (6, 'gj'), (4, NULL), (25, 'zncwu')
INSERT INTO t3 (k, s) VALUES (8, 'kzrz')
COMMIT
UPDATE t2 SET c = c || 'itpdm', n = 29 WHERE (a >= -30) OR ('cy' <> 'c')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v - 1 AS al0, id AS al1 FROM t1 WHERE (name <> name) OR (NOT (id >= id))
DELETE FROM t3 WHERE ((k <> k) OR (s > s)) AND (k > -12)
SELECT s FROM t3 WHERE (k IS NULL) AND ((k IS NULL) AND (s >= s))
UPDATE t2 SET n = n % 7, c = 'hu' WHERE NOT (c > c)
INSERT INTO t3 (k, s) VALUES (25, 'n'), (12, NULL)
INSERT INTO t1 (id, v, name) VALUES (17, 27, 'lnhca'), (17, 11, NULL), (39, -47, 'wfqx')
SELECT n FROM t2 WHERE c < c
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT c, n / -3 AS al1 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE (k + 1 < -29) AND (k >= k)
SELECT b, n FROM t2
SELECT n % -3 AS al0, c, c FROM t2
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 13, 'wr'), (4, 6, 7, 'hv')
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'jdwx'), (28, 'xbfsk')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (30, 38, 'oqzak')
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 36, 't'), (5, 3, 18, 'lpcr')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -8, 'kq'), (0, 3, -20, NULL)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT v + 4 FROM t1 WHERE NOT (id - 8 <> -48)
INSERT INTO t1 (id, v, name) VALUES (36, -15, 'caky'), (-3, -37, 'dvuqv')
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'vmxuj'), (16, 30, 'ew'), (17, -41, 'ix')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (29, 'm'), (1, NULL), (1, 'gdg')
UPDATE t1 SET name = name || 'aa' WHERE (id IS NULL) AND (NOT (id >= v))
DELETE FROM t1
UPDATE t3 SET s = s || 'oqj' WHERE k + 6 < 13
SELECT n + 8, a % 3 AS al1, b AS al2 FROM t2 WHERE 'ovovy' || c <= 'y'
DELETE FROM t3 WHERE k <> k
INSERT INTO t3 (k, s) VALUES (25, 'ubqzu'), (20, NULL)
SELECT a AS al0, a, a + 1 FROM t2 WHERE NOT (b >= -19)
INSERT INTO t1 (id, v, name) VALUES (15, 5, NULL), (28, 27, 'py')
SELECT name FROM t1
DELETE FROM t1
ROLLBACK
BEGIN
DELETE FROM t3 WHERE k * 2 = -21
UPDATE t1 SET v = v + 3 WHERE v IS NULL
SELECT id, id + 3 AS al1, v AS al2 FROM t1 WHERE name IS NULL
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (20, -3, NULL), (30, -6, 'sqowt'), (15, -8, 'gn')
SELECT v, id FROM t1
INSERT INTO t3 (k, s) VALUES (24, NULL), (28, 'wlldg'), (28, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (27, 38, 'nj')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, b, c FROM t2 WHERE c IS NULL
SELECT s, k FROM t3 WHERE k < -9
SELECT s FROM t3 WHERE NOT (NOT (k <> k))
DELETE FROM t2 WHERE (b >= n) AND ((n + 2 = 49) OR (c IS NOT NULL))
SELECT name, v FROM t1 WHERE name = name
INSERT INTO t3 (k) VALUES (15), (30)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -19, NULL), (4, 4, 0, 'xhzn')
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'eeku'), (4, 2, NULL, 'pnqn')
COMMIT
UPDATE t1 SET name = 'yyorv', v = 11 WHERE 'jzqxr' = 'ndbla'
BEGIN
SELECT name, v, id FROM t1 WHERE NOT (id + 5 < 24)
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT k + 2 AS al0 FROM t3 WHERE NOT ((s >= s) OR (s = s))
SELECT b, a % 2 AS al1 FROM t2
DELETE FROM t1 WHERE NOT (NOT (46 > -39))
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -6, 'adxic')
DELETE FROM t3 WHERE (('ttla' || s <> 'ijxz') AND (k - 4 = 15)) AND ((k % 3 > -29) OR (s IS NULL))
DELETE FROM t3 WHERE s < 'to'
COMMIT
BEGIN
SELECT a AS al0, c, n / 7 AS al2 FROM t2 WHERE b > 32
SELECT v FROM t1 WHERE name >= name
SELECT v, id, id FROM t1 WHERE id + 4 <= 23
SELECT * FROM t3 WHERE k <> -3
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 49, 'o')
UPDATE t3 SET s = s || 'cz'
SELECT v FROM t1 WHERE ((name <> name) AND (v % 3 <> 5)) AND ((id IS NULL) OR (name >= name))
DELETE FROM t2 WHERE a - 7 <= 8
SELECT c FROM t2 WHERE (n = a) AND (c < c)
SELECT s, s, s FROM t3 WHERE NOT ((s >= s) AND (k = k))
INSERT INTO t3 (k) VALUES (30), (19)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE (c || 'e' <= 'hs') OR (n = n)
DELETE FROM t2 WHERE ((c >= c) AND ('t' <> 'qufhq')) AND ((a - 7 <> -41) AND (c IS NULL))
SELECT id, -41 AS al1, id FROM t1
SELECT k + 6 AS al0 FROM t3 WHERE k IS NULL
INSERT INTO t3 (k, s) VALUES (27, 'l'), (7, 'q'), (7, 'ir')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
DELETE FROM t1
SELECT k, k AS al1, k + 1 FROM t3 WHERE -49 > 0
INSERT INTO t1 (id, v, name) VALUES (9, NULL, NULL), (-1, -32, 'uctje')
SELECT b % 3, a AS al1, c FROM t2 WHERE c <> c
INSERT INTO t3 (k) VALUES (25)
COMMIT
BEGIN
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (35, -17, 'ytkx'), (16, 21, 'god')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = 'zlicv' WHERE (k + 2 = 38) AND ((k <> -46) AND (k <> k))
UPDATE t2 SET c = 'l' WHERE n = a
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -4, 'ndwv')
DELETE FROM t3 WHERE (NOT (s > s)) OR ((k <> 35) AND (s = s))
DELETE FROM t3
ROLLBACK
BEGIN
UPDATE t1 SET v = 19, name = 'djh'
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -10, 'fjcj')
UPDATE t2 SET n = 18, c = c || 'wgg'
INSERT INTO t1 (id, v, name) VALUES (13, -30, 'wpj')
INSERT INTO t1 (id, v, name) VALUES (39, 23, 'nozkc'), (26, NULL, 'n')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (19, 'k'), (3, 'gev')
SELECT * FROM t3 WHERE NOT (NOT (k - 5 <= -24))
INSERT INTO t1 (id, v, name) VALUES (6, 31, 'ptbfh'), (38, -33, 'yhbd')
SELECT id, id AS al1, v AS al2 FROM t1 WHERE name IS NOT NULL
DELETE FROM t3 WHERE (k * 2 = -34) AND (NOT (s IS NOT NULL))
SELECT * FROM t3 WHERE k = -20
UPDATE t2 SET n = 48 WHERE 46 >= 29
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (35, 50, 'wko'), (35, -35, NULL)
BEGIN
UPDATE t1 SET v = v % -3 WHERE NOT ((name IS NOT NULL) AND (id = id))
INSERT INTO t1 (id, v, name) VALUES (-3, NULL, 'oujp'), (33, -34, 'dikcx'), (26, 23, 'ickbp')
UPDATE t3 SET s = 'het' WHERE (('kb' > 'xc') OR (s IS NOT NULL)) AND ((k = k) AND (s = 'nurc'))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k, k AS al1 FROM t3
SELECT name, id AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 32, 'hth'), (3, 4, -14, 'k')
SELECT v AS al0 FROM t1
INSERT INTO t3 (k) VALUES (19)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, -45, NULL), (20, -37, 'jfat'), (29, -38, NULL)
UPDATE t2 SET c = NULL
INSERT INTO t3 (k) VALUES (18), (27)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = -34, name = name || 'yejiv' WHERE name >= 'gxyh'
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'yntap'), (23, 27, 'yt')
SELECT -32 FROM t1
DELETE FROM t1 WHERE id > 20
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = s || 'eozzn' WHERE NOT (k <= k)
SELECT * FROM t1 WHERE v >= id
DELETE FROM t1 WHERE NOT ((name IS NOT NULL) AND (id < id))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
BEGIN
UPDATE t3 SET s = 'j' WHERE NOT ('p' > 'gvgjv')
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, NULL, 'yi'), (3, 4, NULL, 'tau')
UPDATE t1 SET v = v % -3 WHERE NOT (name <= name)
SELECT k FROM t3 WHERE 41 <> -22
SELECT v FROM t1 WHERE (name || 'hian' <= 'wp') AND (NOT ('kak' || name = 'l'))
INSERT INTO t1 (id, v, name) VALUES (30, -14, 'nio'), (-1, 48, 'zvtas')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -18, 'baa'), (6, 6, NULL, 'n')
SELECT * FROM t3 WHERE NOT ((s IS NULL) OR (s < 'vvs'))
INSERT INTO t1 (id, v, name) VALUES (22, 9, 'alr'), (28, -13, 'oi')
SELECT n FROM t2 WHERE ((n % 3 = 47) AND (c < c)) AND ((n - 9 <> 27) OR (c IS NULL))
SELECT * FROM t3 WHERE k <> 14
SELECT c FROM t2 WHERE c <> c
INSERT INTO t3 (k, s) VALUES (30, NULL)
SELECT * FROM t1 WHERE ((v + 1 > -40) OR (v IS NOT NULL)) AND (name IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (27, 'oloyc'), (30, 'hvfa'), (6, 'exlag')
SELECT k FROM t3
ROLLBACK
BEGIN
SELECT * FROM t3 WHERE NOT ((s IS NOT NULL) OR (k < k))
SELECT * FROM t1 WHERE id + 9 < -22
INSERT INTO t3 (k, s) VALUES (24, 'bvsb'), (19, 'zsrc')
SELECT k, k + 5 AS al1 FROM t3 WHERE (k > k) OR (k * 3 <> -12)
INSERT INTO t3 (k, s) VALUES (28, 'lafyg'), (22, NULL), (26, 'va')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -28, 'j'), (1, 2, 18, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t2
UPDATE t2 SET n = 48, c = c || 'cs' WHERE c || 'j' <> 'zzns'
UPDATE t2 SET n = n % 2, c = 'scmou'
COMMIT
INSERT INTO t1 (id, v, name) VALUES (16, -41, 'l'), (8, -16, 'sofa'), (34, 39, 'q')
BEGIN
SELECT k FROM t3 WHERE k <= 49
INSERT INTO t3 (k, s) VALUES (20, 'kyfof')
SELECT -50, n FROM t2 WHERE (n >= -26) OR (c >= c)
SELECT k, k FROM t3 WHERE k <> k
COMMIT
BEGIN
UPDATE t2 SET n = 28, c = 'ng' WHERE NOT (a <= 42)
UPDATE t3 SET s = 'cy'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (-1, 15, NULL)
UPDATE t2 SET n = n + 5 WHERE (n > n) OR (a * 3 > 0)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (6, 'm'), (20, 'pi'), (25, 'urauk')
UPDATE t1 SET name = name || 'v', v = v + 9 WHERE NOT (name || 'nf' <> 'nvo')
INSERT INTO t3 (k, s) VALUES (5, 'mbjhx'), (27, 'hmfn')
INSERT INTO t1 (id, v, name) VALUES (35, -6, 'aq'), (15, -31, 'pxbqw')
UPDATE t3 SET s = s || 'ufsu' WHERE k = k
UPDATE t1 SET v = v % -3, name = name || 'dm'
UPDATE t3 SET s = 'l' WHERE (s <> s) AND (k > 30)
INSERT INTO t1 (id, v, name) VALUES (19, -19, 'f'), (-5, -7, 'lx')
INSERT INTO t3 (k, s) VALUES (26, 'g'), (11, 'ctflp')
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (3, -24, 'lsel'), (5, -4, NULL), (-3, 4, 'lvg')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT a + 5 AS al0 FROM t2 WHERE ((a + 9 >= 28) AND (a IS NULL)) OR ((c < 'xby') AND (c > c))
INSERT INTO t1 (id, v, name) VALUES (26, -17, NULL), (28, 12, 'pj')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (29, 'zcv'), (0, 'qc'), (29, NULL)
DELETE FROM t3 WHERE k IS NULL
SELECT v + 9, v + 2 AS al1 FROM t1 WHERE v + 9 <> -20
ROLLBACK
BEGIN
SELECT n - 9, b, a FROM t2 WHERE (a < n) AND ((b IS NULL) OR (c IS NOT NULL))
DELETE FROM t1 WHERE ((name <= name) AND (id >= v)) OR (id < -19)
SELECT v, id, v + 7 FROM t1 WHERE NOT ((name >= name) AND (v < id))
SELECT * FROM t1
DELETE FROM t2 WHERE NOT (a IS NULL)
SELECT id, name, v FROM t1 WHERE (v IS NOT NULL) OR (v + 4 >= 40)
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -44, 'tc'), (6, 1, NULL, NULL), (1, 0, 50, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE NOT ((c < c) OR (n % 3 <= 2))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = 'vsg' WHERE (NOT (k < 4)) AND (k + 3 = -31)
SELECT name, id, name FROM t1
SELECT * FROM t3 WHERE k - 4 = -3
SELECT * FROM t3 WHERE k = 17
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -19, 'acpm'), (0, 5, NULL, 'at'), (0, 2, NULL, 'hubsx')
DELETE FROM t2 WHERE NOT (c >= 'tyvfh')
SELECT * FROM t1 WHERE (v IS NOT NULL) OR (name IS NOT NULL)
SELECT s FROM t3 WHERE ((s <= s) AND (s > 'u')) OR ((k > k) OR (k > -15))
COMMIT
BEGIN
SELECT k FROM t3 WHERE 'u' >= 'fob'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 21, 'ajix')
UPDATE t3 SET s = 'nbz' WHERE ((s > s) OR (s <> s)) AND (s <= s)
INSERT INTO t3 (k, s) VALUES (17, 'vmv')
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -19, 'c'), (2, 6, -16, 'pqvjx'), (2, 1, -37, 'rlx')
SELECT id AS al0, v, id % 7 FROM t1 WHERE id > 28
UPDATE t1 SET name = name || 'b' WHERE name || 'vnqkj' = 'rhgbd'
INSERT INTO t3 (k) VALUES (2), (17), (9)
INSERT INTO t3 (k, s) VALUES (19, 'fdyfh'), (0, 'j'), (8, 'rts')
SELECT k % 2 FROM t3
SELECT b AS al0 FROM t2
UPDATE t2 SET n = n + 2
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (8, 25, 'zpf'), (17, -12, NULL), (16, NULL, 'ua')
UPDATE t2 SET n = n - 2, c = c || 'nt' WHERE NOT ((c >= c) AND ('dtjcr' > 'g'))
INSERT INTO t3 (k) VALUES (28)
SELECT c, c FROM t2
SELECT v, id FROM t1 WHERE NOT ((id * 2 >= -4) AND ('p' > 'kvpi'))
INSERT INTO t3 (k, s) VALUES (16, 'nm')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -8, 'ual'), (5, 2, -39, 'dlye'), (4, 5, -4, 'lbfg')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'gds'
DROP TABLE IF EXISTS t2
SELECT name FROM t1 WHERE (NOT (id < id)) OR (name < name)
UPDATE t3 SET s = s || 'ckdy' WHERE NOT (NOT (k IS NULL))
UPDATE t2 SET n = n + 9
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -39, 'jgzz'), (2, 1, 27, 'w')
UPDATE t1 SET v = 21, name = 'vh' WHERE (name IS NOT NULL) AND ((v > v) AND (name <> name))
UPDATE t1 SET name = 'pj'
DELETE FROM t1 WHERE name > name
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, NULL, 'v')
INSERT INTO t1 (id, v, name) VALUES (-4, -21, 'grw'), (29, -23, NULL), (29, -4, 'ku')
COMMIT
BEGIN
SELECT -23 AS al0, k FROM t3 WHERE NOT (s <= s)
UPDATE t3 SET s = s || 'jgn'
DELETE FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 50, 'cvij')
UPDATE t1 SET v = v % 7, name = name || 'zdw' WHERE (name < name) OR (id + 8 >= -22)
SELECT b, c FROM t2 WHERE n IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (13, 3, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k % 3 AS al0, k, k FROM t3 WHERE (s <> s) AND (k IS NULL)
SELECT c, n - 7, n - 2 AS al2 FROM t2 WHERE NOT (c = 'trca')
INSERT INTO t3 (k, s) VALUES (8, 'xs'), (1, 'jyi'), (2, 'gssun')
SELECT s, k % 3 FROM t3
INSERT INTO t3 (k) VALUES (13)
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -25, 'tlovp')
INSERT INTO t1 (id, v, name) VALUES (-1, -36, 'omdw'), (28, -19, 't')
COMMIT
BEGIN
DELETE FROM t1
SELECT name FROM t1 WHERE ((id % 7 <= -12) OR (id <> id)) OR ((id = id) AND (v + 2 >= -44))
INSERT INTO t3 (k) VALUES (9), (6)
INSERT INTO t1 (id, v, name) VALUES (39, NULL, 'r'), (1, 27, 'yirg')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 11, 'gytm'), (2, 4, 39, 'wgefu')
UPDATE t3 SET s = s || 'iu'
UPDATE t2 SET c = c || 'r', n = n - 6 WHERE NOT (c = c)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b FROM t2 WHERE NOT ((n < -27) AND (c >= c))
INSERT INTO t1 (id, v, name) VALUES (19, -2, 'fj')
DELETE FROM t3 WHERE k * 3 <= -27
SELECT * FROM t1 WHERE (name = 'p') OR ((id IS NOT NULL) OR (id < v))
UPDATE t3 SET s = 'aovxn' WHERE (s <= s) OR ((k > k) OR (s > s))
SELECT * FROM t2 WHERE (NOT (c >= c)) AND ((a <= n) AND (b < -39))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -13, 'a'), (1, 6, NULL, NULL), (6, 2, NULL, 'h')
DELETE FROM t1 WHERE -36 = 38
UPDATE t3 SET s = s || 'dqdok' WHERE ((k > k) OR (k IS NOT NULL)) AND (s >= 'j')
SELECT v + 6 AS al0 FROM t1 WHERE (id > -45) AND ((name IS NULL) OR (name > name))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
BEGIN
UPDATE t1 SET v = 19
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (9, 22, 'v')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (4, 4, 'ti'), (39, 42, NULL), (34, NULL, 'o')
UPDATE t2 SET c = c || 'k' WHERE (b <> -10) AND ((n IS NULL) AND (c >= c))
INSERT INTO t3 (k, s) VALUES (27, 'suwv')
INSERT INTO t3 (k, s) VALUES (6, 'pyjp'), (14, 'luaq')
SELECT * FROM t1
DROP TABLE t2
SELECT * FROM t1 WHERE (id > v) AND (name > name)
INSERT INTO t3 (k, s) VALUES (5, NULL), (23, 'xuo'), (5, 'bmhj')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k, k / 7 AS al1, s FROM t3 WHERE k <> 30
SELECT * FROM t1 WHERE v >= -29
INSERT INTO t3 (k) VALUES (8), (13), (22)
SELECT * FROM t1 WHERE v = 7
INSERT INTO t1 (id, v, name) VALUES (9, -49, 'piabj'), (32, -41, 'dwtd'), (11, -34, 'ejk')
DROP TABLE t3
UPDATE t1 SET name = name || 'cmgxv' WHERE v <> v
COMMIT
BEGIN
UPDATE t3 SET s = 'txkhm' WHERE NOT (s >= s)
SELECT v % 2, name, v FROM t1 WHERE 'eibt' || name <> 'xq'
SELECT id, id FROM t1 WHERE id IS NULL
UPDATE t2 SET c = c || 'u' WHERE c <> c
INSERT INTO t1 (id, v, name) VALUES (3, 13, NULL), (24, NULL, NULL)
DELETE FROM t1 WHERE name >= name
SELECT * FROM t3 WHERE ((24 <> -23) OR (k IS NULL)) OR (NOT (k - 9 > 7))
INSERT INTO t1 (id, v, name) VALUES (11, 49, 'qzhor'), (31, 22, NULL), (30, NULL, 'ywlte')
UPDATE t1 SET name = 'tx' WHERE id IS NOT NULL
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
DELETE FROM t2 WHERE ((c IS NOT NULL) AND (c <> c)) AND (NOT (c || 'skx' = 'aydzi'))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT b % -3, b FROM t2 WHERE c >= c
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = c || 'wc', n = n % 2 WHERE (n + 2 = 25) AND (b > 43)
DELETE FROM t3 WHERE NOT (NOT (s <= s))
SELECT k AS al0 FROM t3 WHERE k >= k
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'z' WHERE NOT ((k * 3 <= 45) AND (s || 'zix' > 'zm'))
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 25, NULL), (3, 6, -5, NULL), (3, 5, -31, 'n')
SELECT n, c FROM t2
UPDATE t2 SET n = n + 6, c = c || 'l' WHERE ((n IS NOT NULL) AND (n IS NULL)) AND ((n <= a) OR (n + 4 >= 7))
INSERT INTO t3 (k, s) VALUES (13, 'tuf'), (30, 'l')
INSERT INTO t1 (id, v, name) VALUES (34, 44, 'z')
SELECT * FROM t3 WHERE s IS NOT NULL
UPDATE t3 SET s = s || 'foo'
INSERT INTO t1 (id, v, name) VALUES (7, 42, 'mje'), (10, 10, NULL)
DELETE FROM t3 WHERE 'dqe' >= 'ci'
SELECT a / 7 AS al0, n FROM t2 WHERE ((b >= -37) AND (c IS NULL)) OR (b % 7 <= -12)
COMMIT
BEGIN
SELECT id + 3, v, 41 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'cgax'), (5, 6, 16, 'qo'), (1, 5, -38, 'glula')
INSERT INTO t1 (id, v, name) VALUES (-2, -37, 'i'), (13, -50, 'g'), (14, -11, 'kzayk')
SELECT s, k, k - 6 AS al2 FROM t3 WHERE ((k < -26) OR (k % -3 <= -44)) OR ((k + 7 > -11) OR (k < -33))
SELECT * FROM t2 WHERE c >= c
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t1 SET name = 'dxmio' WHERE NOT (name < name)
INSERT INTO t1 (id, v, name) VALUES (-5, 25, 'wy')
SELECT * FROM t1 WHERE name > name
UPDATE t1 SET name = 'j', v = v + 3 WHERE name IS NOT NULL
SELECT name, name, name FROM t1
INSERT INTO t3 (k) VALUES (20)
UPDATE t1 SET v = v + 1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (4, NULL, 'vr')
UPDATE t2 SET n = n - 9 WHERE b IS NULL
INSERT INTO t1 (id, v, name) VALUES (33, NULL, 'd')
COMMIT
SELECT * FROM t1
BEGIN
INSERT INTO t1 (id, v, name) VALUES (6, -5, 'y'), (3, -27, NULL), (27, -31, 'ilqqo')
SELECT * FROM t3 WHERE k - 6 >= 10
DROP TABLE t3
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'v'), (37, -16, NULL), (36, 7, 'iirlf')
INSERT INTO t1 (id, v, name) VALUES (35, -13, 'tv')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -22, 'px'), (3, 5, -2, 'rnbc'), (3, 0, -26, 'cfy')
SELECT k, k, k FROM t3 WHERE 'bpp' || s > 'uloy'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t1 SET v = v % -3, name = name || 'pqt'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (-4, 18, 'wax')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT c, n, n FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -4, 'wycz')
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'gvsva' WHERE 'l' < 'lb'
COMMIT
SELECT n FROM t2 WHERE (('mcp' = 'qh') AND (c < c)) OR (b IS NOT NULL)
BEGIN
SELECT n - 4 AS al0, n FROM t2 WHERE b + 7 > -10
SELECT a, c, n % 7 FROM t2
SELECT a AS al0, c FROM t2 WHERE NOT (NOT (c <= c))
UPDATE t1 SET v = v % -3 WHERE v = id
SELECT k, k FROM t3 WHERE (k < k) OR (NOT (k >= k))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT c, n, c FROM t2 WHERE (a IS NULL) OR (c = c)
COMMIT
BEGIN
SELECT b FROM t2 WHERE ((n >= a) AND ('jlpy' >= 'pd')) OR ((c >= c) AND (c IS NULL))
DELETE FROM t2
SELECT name, id AS al1, v FROM t1 WHERE 'iosne' >= 'z'
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 14, 'wby')
UPDATE t2 SET c = c || 'k', n = n - 7
INSERT INTO t1 (id, v, name) VALUES (16, -31, 'xz')
SELECT * FROM t1 WHERE name < name
UPDATE t3 SET s = s || 'qfv' WHERE NOT ((k * 2 > 25) OR (33 <> -9))
DELETE FROM t2
UPDATE t1 SET name = name || 'sg' WHERE 11 > 41
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t3 WHERE k > k
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
ROLLBACK
INSERT INTO t3 (k, s) VALUES (3, 'uiq')
BEGIN
UPDATE t1 SET v = v - 5, name = 'zrhu' WHERE NOT ((name = name) AND (id >= v))
SELECT id FROM t1 WHERE v < v
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t1 (id, v, name) VALUES (39, -45, 'mwcun'), (31, -24, 'qyeyh')
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -13, 'qbvjs')
UPDATE t3 SET s = 'yd' WHERE ((s <> 's') OR (s <> 'wjtr')) AND ((s || 'ko' <> 'hltcg') OR (s > s))
INSERT INTO t1 (id, v, name) VALUES (8, 14, 'yo'), (15, 37, NULL), (39, -28, NULL)
INSERT INTO t3 (k) VALUES (13)
SELECT v AS al0, v, name FROM t1 WHERE NOT (v - 1 < 11)
DELETE FROM t3 WHERE k > 44
DELETE FROM t2
COMMIT
INSERT INTO t3 (k, s) VALUES (19, 'w'), (28, 'pd'), (23, 'anw')
INSERT INTO t1 (id, v, name) VALUES (38, 26, 'rxcj')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v - 6 WHERE ((id + 7 = 36) OR (id % 3 >= 48)) AND (name <> name)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -47, 'gw'), (5, 0, 2, 'jfie'), (4, 0, 15, 'pxhbj')
SELECT k + 2, k AS al1, s FROM t3
UPDATE t1 SET name = name || 'unz', v = v - 7 WHERE v % 2 < -14
INSERT INTO t1 (id, v, name) VALUES (18, 45, 'y'), (-1, -22, 'tpe')
SELECT b AS al0, a FROM t2
SELECT k FROM t3 WHERE NOT (s IS NOT NULL)
SELECT k, s FROM t3
ROLLBACK
SELECT n / -3, a, n + 3 AS al2 FROM t2 WHERE NOT ((n IS NULL) OR (b % 7 <= -18))
BEGIN
UPDATE t2 SET c = 'gjrg', n = n - 3
INSERT INTO t1 (id, v, name) VALUES (-2, 14, 'zwz')
SELECT * FROM t2 WHERE c <= c
SELECT -32 AS al0, n % -3, -6 AS al2 FROM t2 WHERE ((-40 <= 8) OR (n < -22)) AND (n = a)
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -36, 'ohgi'), (4, 6, 18, 'ephaj'), (6, 5, 4, 'syng')
UPDATE t3 SET s = 'vfzmn' WHERE ((k >= -14) OR (s < 'u')) OR (NOT (k + 1 >= 50))
SELECT b, a FROM t2 WHERE b + 7 >= 17
SELECT -37, a FROM t2 WHERE (b IS NOT NULL) AND (a - 4 < -8)
INSERT INTO t1 (id, v, name) VALUES (12, -11, 'rk')
DELETE FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = 36, name = 'v' WHERE name || 'sm' = 'ytfj'
UPDATE t2 SET c = c || 'grrs', n = n % 7 WHERE (c IS NULL) OR ((c IS NOT NULL) OR (c <> c))
INSERT INTO t3 (k, s) VALUES (28, 'wdecn')
INSERT INTO t1 (id, v, name) VALUES (11, NULL, 'v'), (36, 12, 'e')
INSERT INTO t3 (k) VALUES (12)
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, NULL), (2, 5, -4, 'ekc'), (0, 5, NULL, NULL)
SELECT v / -3, id, id FROM t1 WHERE v IS NULL
INSERT INTO t3 (k, s) VALUES (10, 'liq')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (8, 'mbil')
UPDATE t3 SET s = s || 'pbn' WHERE s <= s
SELECT k, s FROM t3 WHERE (s IS NULL) AND ('eaolu' || s <= 'uqmjv')
SELECT * FROM t2
ROLLBACK
INSERT INTO t3 (k) VALUES (15)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3 WHERE NOT (NOT (k > 13))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 1, 'onb'), (2, 5, 12, 'h'), (3, 6, 43, 'seyy')
COMMIT
UPDATE t1 SET name = 'ft' WHERE (v >= 38) OR (v IS NOT NULL)
UPDATE t2 SET c = c || 'p' WHERE (c <= c) OR ((a IS NOT NULL) AND (a <= a))
BEGIN
SELECT v, v, id FROM t1 WHERE NOT (v = id)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -28, 'jf'), (3, 4, 15, 'lwmk'), (3, 6, 40, 'k')
DELETE FROM t2
SELECT n, a % 2 AS al1 FROM t2
UPDATE t2 SET c = c || 'katmp', n = 2
SELECT k - 3 AS al0, k % -3 FROM t3
COMMIT
SELECT a, a, b % -3 FROM t2
UPDATE t3 SET s = 'w' WHERE k > -17
DELETE FROM t1 WHERE name IS NULL
DELETE FROM t3 WHERE k <= 11
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'g' WHERE k <= -27
INSERT INTO t1 (id, v, name) VALUES (7, 38, 'heo'), (17, 25, 'ep'), (-3, 3, 'u')
ROLLBACK
UPDATE t1 SET name = name || 'rku' WHERE ((v > v) AND (id + 6 = -25)) OR ((v > 26) OR (id + 8 < 10))
BEGIN
UPDATE t2 SET n = n + 2
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (36, 8, 'u'), (2, 35, 'oyjqy')
DELETE FROM t1 WHERE name >= name
INSERT INTO t3 (k, s) VALUES (5, 'hifel')
INSERT INTO t3 (k, s) VALUES (20, 'v')
INSERT INTO t3 (k) VALUES (1), (18)
INSERT INTO t1 (id, v, name) VALUES (39, -25, 'cmqld')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (1, 47, 'nzot'), (2, -9, 'slh')
SELECT name FROM t1 WHERE (id - 1 <> -27) OR (('vt' = 'r') OR (name IS NOT NULL))
UPDATE t2 SET c = c || 'uspx'
BEGIN
INSERT INTO t1 (id, v, name) VALUES (13, -42, 'zkb'), (18, 47, 'q')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 14, NULL), (1, 6, 5, 'gbwk')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t1 (id, v, name) VALUES (11, 34, 'xoxs')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k, k FROM t3
COMMIT
INSERT INTO t3 (k, s) VALUES (3, 'ywukr'), (24, 'pnhq')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (23, NULL), (15, 'p'), (9, 'fbfpn')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'hhse' WHERE c > c
DELETE FROM t1 WHERE name < name
COMMIT
UPDATE t1 SET v = v % -3, name = 'sag' WHERE v = id
BEGIN
SELECT k FROM t3 WHERE k = 21
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT k + 5 FROM t3
DROP TABLE IF EXISTS t2
UPDATE t2 SET c = 'fbs' WHERE b = n
UPDATE t2 SET n = 24 WHERE (a IS NOT NULL) AND (b <> -37)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (23, 'px')
DELETE FROM t2 WHERE c < c
INSERT INTO t1 (id, v, name) VALUES (19, NULL, 'csfgk')
COMMIT
DELETE FROM t3 WHERE ((k IS NOT NULL) AND (k <> -41)) AND ('dz' || s >= 'ayhpd')
DELETE FROM t2 WHERE b IS NULL
SELECT n AS al0, a - 3 AS al1 FROM t2 WHERE (n >= -15) AND ((c > c) OR ('spf' > 'adrs'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4, name = name || 'teqw' WHERE (name <> 'gv') OR (id % -3 <= -7)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET n = 38, c = 'qzq' WHERE a % 3 > -38
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -21, 'et'), (3, 0, -18, 'jrj')
UPDATE t3 SET s = s || 'w'
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -30, 'irj')
INSERT INTO t1 (id, v, name) VALUES (38, -9, 'on'), (25, -17, 'h')
INSERT INTO t3 (k) VALUES (12)
DELETE FROM t1 WHERE name || 'z' > 're'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = NULL, v = 17 WHERE ((9 = -1) OR (name || 'op' >= 'fk')) AND ((name = name) AND (19 <> 1))
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (-5, -24, 'uk'), (40, -18, NULL), (13, -44, 'fof')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -44, 'ftvbj'), (0, 4, -26, 'zaf')
UPDATE t2 SET n = n - 6, c = 'kbju' WHERE 'utsyl' || c = 'ikw'
UPDATE t2 SET c = 'hvvja', n = n + 4
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'lfu'), (4, 45, 'tzkpa'), (26, 11, 'uem')
UPDATE t3 SET s = s || 'rdjh' WHERE (s || 'wd' >= 'xlcru') OR (s IS NOT NULL)
SELECT k FROM t3 WHERE s <= 'gqhhl'
DELETE FROM t2 WHERE n > -33
ROLLBACK
BEGIN
SELECT name, v % 7 AS al1, v FROM t1 WHERE (v >= -9) OR (-14 = 44)
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -19, 'rbx'), (4, 3, 35, 'm'), (2, 2, -6, 'xu')
SELECT c FROM t2 WHERE c >= c
DELETE FROM t3 WHERE ((k < k) AND ('xwp' || s = 'yc')) OR (s = 'l')
SELECT * FROM t3 WHERE ((k <= k) AND (k = k)) AND ('xr' = 'k')
SELECT * FROM t3 WHERE k + 4 <= 40
COMMIT
BEGIN
UPDATE t1 SET name = name || 'm' WHERE v + 1 <> -27
SELECT * FROM t2 WHERE c IS NOT NULL
INSERT INTO t3 (k) VALUES (5)
SELECT name, v + 2 FROM t1 WHERE (id <> 19) AND (NOT (-31 = 19))
SELECT v, v / 3 FROM t1
SELECT * FROM t1 WHERE v >= id
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, NULL, 'gfktg'), (1, 3, -13, 'bh'), (5, 2, 10, 'kdnl')
UPDATE t1 SET name = 'rzkw' WHERE name < 'n'
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 44, 'hcw'), (3, 1, NULL, 't')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (8)
INSERT INTO t3 (k) VALUES (12), (9), (19)
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 20, 'iswm'), (4, 2, 5, 'myfp'), (3, 0, 2, 'rn')
SELECT k FROM t3 WHERE k > k
INSERT INTO t1 (id, v, name) VALUES (22, -22, 'k'), (0, NULL, 'iylk')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -43, NULL), (6, 2, -26, 'i')
SELECT -13 AS al0 FROM t1 WHERE id IS NOT NULL
DELETE FROM t2 WHERE b * 3 >= 47
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v % -3, name = name || 'hus'
DELETE FROM t3
SELECT * FROM t1 WHERE NOT ((id * 2 = 36) AND (id <= -44))
SELECT id, v, name FROM t1 WHERE ((id % 3 > -37) OR (v - 6 = -6)) AND ((v - 1 >= 40) OR (id - 2 > -8))
SELECT * FROM t1 WHERE v + 5 > -33
COMMIT
SELECT * FROM t2 WHERE 'tlfvz' <= 'q'
INSERT INTO t3 (k) VALUES (25), (4), (5)
BEGIN
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, NULL, 'joiok')
SELECT * FROM t2 WHERE NOT (NOT (c <> c))
INSERT INTO t1 (id, v, name) VALUES (29, -37, 'om'), (5, -22, 'plk')
UPDATE t1 SET v = v + 6, name = name || 'seaa'
SELECT * FROM t2
UPDATE t3 SET s = 'ndtce'
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (13), (20)
SELECT c FROM t2 WHERE 'bfl' <> 'iiq'
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 32, 'jxwzk'), (4, 6, 30, NULL)
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (27, -12, 'vwyp'), (26, NULL, 'amzm'), (27, NULL, 'tidh')
SELECT * FROM t2 WHERE ((n <> 25) OR (n >= b)) OR ((n >= b) AND (b IS NOT NULL))
SELECT b / 7 FROM t2
UPDATE t3 SET s = s || 'wovp' WHERE (NOT (k >= k)) OR (k <> -42)
SELECT s FROM t3 WHERE (k >= 35) AND (k <= k)
SELECT n / 3 FROM t2 WHERE c IS NOT NULL
UPDATE t2 SET n = n - 1
COMMIT
SELECT name, v, v FROM t1 WHERE 'ru' || name <= 'p'
UPDATE t1 SET v = v + 6, name = 'ptwc'
BEGIN
SELECT c, c FROM t2 WHERE b >= 25
DELETE FROM t2 WHERE (n + 3 > -50) OR (NOT (b - 9 <= -2))
UPDATE t1 SET name = name || 'pawi', v = v - 2
UPDATE t2 SET n = n % 2 WHERE n IS NULL
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'oxgcm'), (36, 45, 'rgi'), (11, -4, 'c')
UPDATE t3 SET s = 'qifl' WHERE s IS NULL
SELECT b + 2 AS al0 FROM t2 WHERE b IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, 2, 'vrqn'), (11, 3, 'tta'), (27, 11, NULL)
DELETE FROM t2 WHERE n IS NULL
INSERT INTO t1 (id, v, name) VALUES (9, 17, NULL), (38, -13, 'p'), (16, 25, 'mz')
INSERT INTO t3 (k, s) VALUES (7, 'nmr'), (3, 'jyzzt'), (27, 'hq')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (11), (12), (19)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (36, -35, 's'), (24, -33, 'qvf'), (37, -31, 'ehogi')
BEGIN
INSERT INTO t3 (k) VALUES (2), (22)
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (27, 's')
SELECT * FROM t3 WHERE k > -9
UPDATE t2 SET c = 'm' WHERE ((b * 3 = 6) AND ('xzhe' = 'fpbzc')) OR ((b <= a) AND (b IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'ex')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = 't', n = n - 8
UPDATE t1 SET name = name || 'goza' WHERE (id > v) AND (name > 'vj')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t1 (id, v, name) VALUES (34, -21, 'ihqtv')
UPDATE t3 SET s = s || 'ee' WHERE NOT (k > k)
ROLLBACK
UPDATE t2 SET n = n + 4, c = c || 'dp'
INSERT INTO t3 (k, s) VALUES (7, 'qjuyp')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t1 (id, v, name) VALUES (17, -9, 'w'), (5, -32, 'el'), (2, -4, 'bxsi')
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 'emvva'), (29, 'koe')
SELECT v / -3, name FROM t1 WHERE (NOT (name IS NOT NULL)) AND (NOT (name IS NOT NULL))
DELETE FROM t2 WHERE n IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT a AS al0 FROM t2 WHERE (NOT (c < 'ubl')) AND ((c <= c) OR (b <> n))
SELECT k AS al0, k, k AS al2 FROM t3 WHERE NOT (NOT (s <> 'zv'))
UPDATE t1 SET v = v - 2, name = name || 'meij'
INSERT INTO t1 (id, v, name) VALUES (34, -19, 'up'), (17, 35, 'pu'), (2, -4, 'hhqap')
INSERT INTO t1 (id, v, name) VALUES (23, 33, NULL), (32, -24, 'uk')
COMMIT
BEGIN
SELECT name FROM t1 WHERE v - 3 > 44
INSERT INTO t3 (k, s) VALUES (3, 'uaiyo'), (29, 'cic'), (9, 'mezy')
UPDATE t3 SET s = 'gtcj' WHERE 'bu' || s > 'c'
SELECT k - 4, k AS al1, k FROM t3 WHERE 'jcjby' || s <= 'oizq'
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 33, 'q')
INSERT INTO t1 (id, v, name) VALUES (1, -30, NULL), (11, 45, 'fp')
INSERT INTO t1 (id, v, name) VALUES (7, 19, 'vdij'), (37, -39, NULL)
COMMIT
BEGIN
UPDATE t2 SET c = 'wbn', n = n % 3 WHERE NOT (NOT (a + 6 > 37))
UPDATE t2 SET n = 34, c = 'veyzl' WHERE ((b % 2 < -23) AND (b < b)) AND (b < a)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT name FROM t1 WHERE ((id >= 27) AND (v + 5 > 34)) OR (NOT (name IS NULL))
DELETE FROM t2 WHERE NOT (NOT (8 > -48))
INSERT INTO t1 (id, v, name) VALUES (5, -30, NULL), (4, NULL, NULL), (25, -16, 'aw')
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, NULL, 'qbdr'), (3, 6, -2, 'k')
DELETE FROM t3
UPDATE t3 SET s = 'tl'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, 41, 'c'), (-1, NULL, NULL), (39, 45, 'yrkcc')
SELECT k - 4, k % -3 AS al1, k FROM t3 WHERE NOT ((k = 30) AND (k % 7 >= -28))
SELECT k FROM t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t1 SET v = v + 8, name = name || 'z' WHERE ((name = name) AND (v = v)) AND ((name < name) OR ('iej' || name >= 'tgg'))
UPDATE t1 SET v = 37 WHERE name = 'u'
INSERT INTO t1 (id, v, name) VALUES (22, 30, 'uvhef'), (37, -43, 'zj')
SELECT k, k - 6, k FROM t3 WHERE NOT (NOT (s || 'vo' >= 'uy'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 46, 'riua')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'pgdhx' WHERE s IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT name, v FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 38, 'vwawf'), (4, 0, NULL, 'ikoz')
SELECT k - 6 AS al0, k, s FROM t3 WHERE ((s > s) AND (k > -1)) AND (k < 27)
INSERT INTO t1 (id, v, name) VALUES (-2, -14, 'bf')
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 1, name = 'k' WHERE (name || 'fu' < 'umiw') OR ((name = name) AND ('rj' || name >= 'iv'))
SELECT c, 50 FROM t2
SELECT id AS al0 FROM t1 WHERE ((v = v) AND (v IS NOT NULL)) OR ((name < name) AND (name > name))
SELECT k + 8 AS al0, k + 1 AS al1 FROM t3 WHERE s < 'd'
COMMIT
BEGIN
UPDATE t3 SET s = s || 'ppcv' WHERE (k = k) OR (k IS NULL)
INSERT INTO t1 (id, v, name) VALUES (0, 13, 'eqamr')
DROP TABLE t3
SELECT * FROM t2 WHERE (a IS NULL) AND ((c >= c) OR (a <= a))
UPDATE t3 SET s = s || 'gdcvi' WHERE (s >= s) OR ((s <= s) OR (k IS NOT NULL))
SELECT k + 9 AS al0, k / 7, s FROM t3
UPDATE t1 SET name = NULL, v = v % 2 WHERE (id >= v) OR (id >= 2)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 35, 'z'), (5, 0, NULL, 'eu')
UPDATE t3 SET s = s || 'xl' WHERE (NOT (s || 'nyvk' < 'v')) OR (k < k)
SELECT k FROM t3
COMMIT
INSERT INTO t3 (k, s) VALUES (9, 'xs'), (26, 'xug')
BEGIN
UPDATE t1 SET name = name || 'dyju' WHERE ((id <= v) AND (name IS NOT NULL)) AND (v = id)
DELETE FROM t3 WHERE k IS NOT NULL
UPDATE t3 SET s = 'rnhk'
INSERT INTO t1 (id, v, name) VALUES (31, NULL, NULL), (5, -5, 'ggfe'), (30, -50, 'ac')
SELECT b + 2, b FROM t2 WHERE n IS NULL
DELETE FROM t3
UPDATE t3 SET s = s || 'xur' WHERE NOT ((s > s) OR ('i' || s < 'snrpz'))
SELECT * FROM t3 WHERE NOT (s < s)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 39, 'etkn'), (5, 1, 37, 'mnbqb')
UPDATE t1 SET v = v % 7
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = c || 'l'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, 40, NULL)
INSERT INTO t3 (k, s) VALUES (26, 'u'), (30, 'oxp'), (12, 'w')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = 'w' WHERE (name IS NULL) AND (v <> -6)
SELECT b FROM t2 WHERE ((a + 4 <= -48) OR (b + 1 < -25)) OR (c >= c)
DELETE FROM t1 WHERE id = -32
UPDATE t2 SET c = 'q', n = n - 7 WHERE b < b
DELETE FROM t2 WHERE (b + 9 <> 22) OR (c > c)
COMMIT
BEGIN
DELETE FROM t3 WHERE (NOT ('lm' || s <= 'lsnyh')) OR (NOT (s = s))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE ((id + 3 < 35) OR (name || 'aga' >= 'vdlsd')) AND ((-45 <> -32) AND (name >= name))
INSERT INTO t3 (k) VALUES (5), (23), (19)
SELECT k, k / 3 AS al1 FROM t3
UPDATE t3 SET s = s || 'b'
SELECT * FROM t1 WHERE (v IS NULL) OR ((v <= -40) OR (name > name))
SELECT * FROM t3 WHERE NOT ((k % -3 >= -47) OR (s IS NOT NULL))
UPDATE t1 SET name = name || 'hh', v = v % 2 WHERE v IS NOT NULL
DELETE FROM t2 WHERE ((a IS NOT NULL) OR ('udb' || c <= 'oqyp')) AND ('agog' || c = 'fh')
COMMIT
BEGIN
SELECT b, c FROM t2 WHERE a = b
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t1 WHERE ((name > 'ld') OR (name = 'jvhaq')) OR (NOT (v IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -43, 'btmn'), (3, 5, -16, 'aoy'), (4, 3, 17, 'twyp')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (31, -37, 'gbrx'), (-1, -36, NULL), (15, -16, 'm')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT name FROM t1
SELECT * FROM t2 WHERE ((-44 < 6) AND ('ey' <= 'sjrdp')) AND (('r' || c > 'rdds') OR (a = 36))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE name < 'xo'
SELECT * FROM t1 WHERE (id > 5) OR ((id <> id) AND (name >= name))
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -13, 'sbnb'), (5, 1, -19, 'wtns')
UPDATE t3 SET s = 'mxskb'
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (6, 'or'), (26, 'tks'), (21, 'cowd')
DELETE FROM t2 WHERE c IS NULL
DELETE FROM t1 WHERE (v IS NULL) AND (id < -25)
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -49, NULL), (3, 6, -42, 'nppm'), (2, 0, -22, 'u')
SELECT * FROM t2 WHERE (b >= b) AND (n >= a)
UPDATE t2 SET n = n % 2 WHERE ((-38 < -30) OR ('lvov' || c < 'qqtj')) OR ((a <> -39) AND (a - 2 >= -44))
SELECT n AS al0, c FROM t2 WHERE b <= b
UPDATE t3 SET s = s || 'wzd'
UPDATE t3 SET s = 'ilq' WHERE NOT (s >= 'owu')
SELECT v AS al0 FROM t1
COMMIT
SELECT n, a AS al1 FROM t2 WHERE (c = c) OR ((c <> c) OR (c <= c))
INSERT INTO t1 (id, v, name) VALUES (23, -36, NULL), (11, -19, 'qv'), (12, 23, 'aua')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT s FROM t3
DELETE FROM t3 WHERE (NOT (k * 3 > 42)) OR ((k > 9) AND (s < s))
DELETE FROM t2 WHERE c = c
SELECT * FROM t3 WHERE (NOT (k % -3 <> -23)) OR ((s > s) OR (s IS NULL))
INSERT INTO t3 (k, s) VALUES (18, NULL), (24, 'sjwx')
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 7, 'tj'), (1, 3, 14, NULL), (6, 0, -25, 'nu')
SELECT v % 2, v, v / 3 FROM t1 WHERE (NOT (id % 7 <= 29)) OR (NOT (name <> name))
INSERT INTO t3 (k, s) VALUES (25, 'wwfj'), (14, 'ux'), (23, 'iclkz')
SELECT v, v + 9 FROM t1
SELECT c, c, a AS al2 FROM t2
SELECT id + 3, id AS al1, v + 5 AS al2 FROM t1
SELECT s, k FROM t3
UPDATE t3 SET s = s || 'g' WHERE k <= -31
INSERT INTO t1 (id, v, name) VALUES (38, 3, 'uewmj')
DELETE FROM t1 WHERE ((name IS NOT NULL) AND (name <= name)) OR (name IS NOT NULL)
DELETE FROM t1 WHERE (id <= v) OR (id > v)
COMMIT
BEGIN
SELECT name FROM t1 WHERE id * 3 <= 0
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 18, 'gzus'), (4, 6, -2, 'hhl')
UPDATE t1 SET v = v - 7, name = 'wlyzm' WHERE v > 37
INSERT INTO t3 (k) VALUES (2), (4), (8)
SELECT k, k % 2, s FROM t3 WHERE ((-16 <> -36) AND ('dbkzh' || s > 'nz')) OR ((s < s) OR (s = s))
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -42, 'nwcr'), (0, 2, -17, 'i'), (3, 3, 23, 'v')
UPDATE t1 SET name = 'wuap' WHERE name = name
COMMIT
BEGIN
SELECT * FROM t2 WHERE c || 'winda' = 'edyu'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (40, 28, 'jh'), (23, 4, 'a'), (18, 23, 'cr')
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 16, 'wrd')
SELECT v, v + 3 AS al1, name FROM t1 WHERE NOT (id + 6 = -11)
INSERT INTO t3 (k, s) VALUES (30, 'ivcle'), (26, 'zuje'), (10, 'sqg')
COMMIT
BEGIN
SELECT b FROM t2 WHERE b IS NOT NULL
UPDATE t2 SET c = c || 'krxf' WHERE n < b
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t1 (id, v, name) VALUES (37, 24, 'oi'), (22, 3, 'oq'), (-1, 24, 'qzbfs')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 41, 'nk')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 19, 'rcplh'), (3, 0, NULL, 'w')
SELECT n % 2 AS al0 FROM t2 WHERE NOT (n <> a)
COMMIT
INSERT INTO t3 (k, s) VALUES (27, 'ok')
UPDATE t1 SET name = 'hv' WHERE name IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (11, 'pjn'), (8, 'lj')
UPDATE t3 SET s = 'piatt'
INSERT INTO t3 (k, s) VALUES (24, 'z'), (17, NULL)
SELECT k + 3 AS al0, s, k AS al2 FROM t3
SELECT b + 3 AS al0, b, b FROM t2 WHERE c IS NOT NULL
SELECT v, v AS al1, name FROM t1 WHERE name IS NULL
SELECT id + 8 AS al0 FROM t1 WHERE NOT (name || 'of' > 'ulsi')
SELECT * FROM t1 WHERE (v - 4 <> 30) AND (NOT ('jlj' < 'jwbyf'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (3, -49, 'ev')
COMMIT
UPDATE t3 SET s = s || 'uvtg' WHERE ('y' || s = 'orit') OR (NOT (k <= k))
BEGIN
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'dh'), (0, -31, 'nug'), (28, 5, 'qu')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 43, 'ip')
UPDATE t3 SET s = 'u' WHERE (NOT (k < 39)) OR ('vlsp' > 'ko')
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 4, NULL), (0, 2, 38, 'ynphh')
INSERT INTO t1 (id, v, name) VALUES (31, 41, 'u'), (26, -5, 'jd')
INSERT INTO t3 (k, s) VALUES (20, 'bqd')
UPDATE t2 SET n = n - 9, c = 'd'
SELECT s, k, k FROM t3 WHERE k = k
SELECT k % 2, s FROM t3 WHERE k * 3 <> -17
INSERT INTO t1 (id, v, name) VALUES (29, -3, NULL), (-3, -32, 'xtkw'), (1, 28, 'rpt')
UPDATE t3 SET s = 'ylc' WHERE (s IS NOT NULL) OR (NOT (s || 'yyt' <> 'gadw'))
DELETE FROM t1 WHERE NOT (name < name)
COMMIT
BEGIN
SELECT name, id / 3, id AS al2 FROM t1 WHERE name = name
SELECT s FROM t3
UPDATE t1 SET name = 'ka' WHERE (NOT ('gip' = 'x')) OR (id > id)
ROLLBACK
BEGIN
UPDATE t2 SET c = 'vpwze' WHERE n + 6 <= 36
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -12, 'm')
INSERT INTO t1 (id, v, name) VALUES (9, 5, 'gxwmh')
INSERT INTO t1 (id, v, name) VALUES (30, -2, 'gtpee')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'r'), (19, -39, 'kvi'), (38, -44, 'xckth')
SELECT v, id, v AS al2 FROM t1
SELECT id AS al0 FROM t1
UPDATE t1 SET v = v % 3 WHERE NOT ((id <= -30) OR (v = -27))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (28, -45, 'e'), (14, 37, 'fxrvl')
SELECT k / 2 AS al0 FROM t3
UPDATE t3 SET s = s || 'dc' WHERE s = s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k FROM t3 WHERE k < -2
DELETE FROM t3 WHERE NOT (NOT (s > 'tuola'))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'iaz' WHERE k + 1 > -1
UPDATE t3 SET s = s || 'ja' WHERE NOT (k > k)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v % -3 AS al0 FROM t1 WHERE NOT ((id = id) OR (name IS NOT NULL))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = name || 'mo', v = 13 WHERE ((v > -20) OR (id >= 44)) AND ((name <> name) AND (name IS NOT NULL))
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'x')
UPDATE t1 SET v = v + 7
COMMIT
BEGIN
UPDATE t3 SET s = s || 'dwoq'
INSERT INTO t1 (id, v, name) VALUES (4, 11, 'vudta')
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (-4, 3, 'f'), (24, -45, 'vn'), (16, -37, 'lpinm')
INSERT INTO t1 (id, v, name) VALUES (31, 22, 'cqa')
DELETE FROM t2 WHERE a <= 39
UPDATE t3 SET s = s || 'rzygq'
UPDATE t3 SET s = s || 'twf'
INSERT INTO t3 (k, s) VALUES (20, 'puatf'), (4, 'w'), (0, 'mf')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, -26, 'tpqv'), (1, -35, NULL), (3, -25, 'sw')
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'efgb')
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'llc'), (1, 'pm'), (11, 'q')
INSERT INTO t1 (id, v, name) VALUES (23, -35, 'k'), (8, 34, NULL), (37, -10, 'hg')
SELECT id + 4 FROM t1 WHERE NOT (NOT (id <= v))
INSERT INTO t3 (k, s) VALUES (16, 'lol')
SELECT id FROM t1 WHERE id IS NULL
INSERT INTO t1 (id, v, name) VALUES (32, NULL, NULL), (20, -20, 'azuw'), (-4, -14, 'no')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 18, NULL)
SELECT * FROM t3 WHERE NOT (k <= 36)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (7, 44, 'ohz'), (18, NULL, 'twezf'), (22, -28, 'foly')
BEGIN
UPDATE t1 SET v = -33, name = 'xm' WHERE (v < id) OR ((v IS NOT NULL) AND (name <> name))
DELETE FROM t3 WHERE ((k <> k) OR (k + 9 <= -42)) AND ((k < k) OR (k % -3 = 42))
DELETE FROM t1 WHERE (v < 28) AND (NOT (id + 2 <= 15))
SELECT id FROM t1 WHERE id % 3 >= -21
SELECT n FROM t2 WHERE NOT ((a > n) OR (a <> -47))
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'mz')
DELETE FROM t1
UPDATE t1 SET name = 'qf', v = v + 8 WHERE id >= -36
UPDATE t1 SET name = 'e', v = 12 WHERE id >= v
INSERT INTO t3 (k) VALUES (22), (1), (25)
INSERT INTO t1 (id, v, name) VALUES (-1, 20, 'l')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (8, -27, 'qzrk'), (5, 28, 'wvcxa'), (29, NULL, 'n')
INSERT INTO t1 (id, v, name) VALUES (39, 17, NULL)
SELECT n, c, n FROM t2
UPDATE t3 SET s = 'uok'
INSERT INTO t1 (id, v, name) VALUES (36, -44, 'dxb'), (19, 42, 'xfz'), (38, 47, 't')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (10, 'bju'), (20, 'mop'), (8, 'uxclx')
INSERT INTO t3 (k, s) VALUES (1, 'd'), (20, 'cnk'), (25, 'fxyjy')
UPDATE t2 SET c = 'p', n = -24 WHERE c >= c
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -22, 'rnt'), (4, 1, -25, 'oow'), (5, 5, NULL, 'aivg')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -23, 'nhwlq'), (6, 1, -16, 'nud')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (1, NULL, 'xrrl'), (-1, -4, 'g')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, -35, 'vg')
INSERT INTO t3 (k, s) VALUES (16, 'bbz'), (11, NULL), (27, 'wgba')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE (id >= 43) AND (id > 10)
DELETE FROM t2 WHERE (b <= n) AND (b % -3 = -27)
SELECT 47 FROM t1
INSERT INTO t1 (id, v, name) VALUES (0, -15, 'q'), (23, 5, 'tvs'), (19, 43, NULL)
UPDATE t2 SET c = c || 'auij' WHERE c IS NOT NULL
SELECT id, id AS al1, id FROM t1 WHERE v > -41
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'otrco', v = 45
SELECT v + 5, id + 9 FROM t1 WHERE (NOT (v >= v)) OR ((id < v) OR (name <> 'wik'))
INSERT INTO t1 (id, v, name) VALUES (-3, 10, 'qitic')
INSERT INTO t3 (k, s) VALUES (7, NULL), (13, 'vf')
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t3 WHERE ((k > k) AND (k * 2 <> -38)) OR (NOT (s <= s))
SELECT k FROM t3
DELETE FROM t3
SELECT * FROM t1 WHERE -13 = -16
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (-4, 25, 'tx')
SELECT * FROM t2 WHERE NOT (c <= c)
SELECT n AS al0, c, n AS al2 FROM t2 WHERE NOT (a IS NOT NULL)
UPDATE t1 SET name = 'gutz', v = -44 WHERE id < 32
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE id <> v
SELECT * FROM t3
UPDATE t3 SET s = s || 'w' WHERE NOT (NOT (k >= -6))
INSERT INTO t3 (k, s) VALUES (21, 'q'), (24, 'j')
UPDATE t2 SET n = 12 WHERE (a < 11) OR (n > b)
UPDATE t3 SET s = s || 'zrwgf' WHERE k % 7 <= 20
SELECT k FROM t3 WHERE ((k < k) OR ('nlbh' || s <> 'qbkfx')) AND (NOT (s < 'e'))
DELETE FROM t2 WHERE ('nmgxb' || c <> 'xoeb') OR ((c <> c) OR (a <> n))
INSERT INTO t1 (id, v, name) VALUES (23, -14, NULL)
UPDATE t1 SET name = 'mgwfn', v = -34 WHERE ((v = id) OR (v < -30)) OR ((name IS NOT NULL) AND (id <= 45))
INSERT INTO t3 (k) VALUES (28), (5), (15)
SELECT s, s, k / 2 FROM t3
COMMIT
BEGIN
DELETE FROM t3 WHERE s IS NULL
SELECT b FROM t2 WHERE NOT (c || 'n' <> 'c')
SELECT v, v - 8 AS al1 FROM t1 WHERE name <> name
SELECT id, id % 3 AS al1 FROM t1 WHERE ((id = -20) AND (name || 'pz' >= 'yzppd')) AND (id <= 42)
COMMIT
BEGIN
SELECT a AS al0, c, b FROM t2 WHERE NOT (c > c)
SELECT * FROM t1 WHERE name = name
UPDATE t2 SET c = 'oq', n = n + 7 WHERE ((13 <= 28) AND (c < c)) OR (n <> b)
INSERT INTO t3 (k, s) VALUES (3, 'uyxzy'), (0, 'fmc'), (0, 'nbh')
SELECT * FROM t3
SELECT id / 7 FROM t1 WHERE (NOT (v <> v)) OR (name = name)
SELECT * FROM t3 WHERE NOT (NOT (k - 7 >= 33))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'g'), (2, 2, NULL, 'ctrux')
SELECT name, name, v + 4 AS al2 FROM t1 WHERE NOT ((id < -33) OR (id < id))
COMMIT
INSERT INTO t3 (k, s) VALUES (16, 'kd'), (4, 'e')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (13, 18, 'bt')
INSERT INTO t1 (id, v, name) VALUES (27, 44, 'sfhzv'), (2, 32, NULL), (9, 2, 'sk')
DELETE FROM t3 WHERE k IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (27, -42, NULL), (36, 9, 'ahksx'), (5, -19, 'lni')
SELECT v FROM t1 WHERE 'fdpv' > 'suu'
SELECT name FROM t1 WHERE NOT (NOT (v < 0))
INSERT INTO t1 (id, v, name) VALUES (19, 11, 'v'), (7, -9, 'h'), (13, 29, 'ghmy')
DELETE FROM t3 WHERE NOT ((s > s) AND (s IS NULL))
INSERT INTO t3 (k) VALUES (30)
UPDATE t2 SET n = 33, c = c || 'zdhv' WHERE NOT (NOT (n <> 7))
DELETE FROM t1 WHERE (v < 40) AND (name || 'fcml' >= 'ppw')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -9, 'qrou'), (3, 0, NULL, 'ldaml'), (6, 4, -29, 'd')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1
DELETE FROM t3
UPDATE t2 SET c = c || 'nwsne', n = n + 3 WHERE a IS NULL
DELETE FROM t3 WHERE ((k + 3 = 34) OR (s < s)) OR ((k IS NULL) OR (s || 'rli' <= 'dxigu'))
DELETE FROM t2 WHERE (41 = -40) AND ((c < 'ncm') OR (c >= c))
UPDATE t1 SET v = v % 2, name = name || 'jspsi' WHERE NOT ((id % 7 > 32) AND (name > name))
INSERT INTO t3 (k) VALUES (17)
INSERT INTO t1 (id, v, name) VALUES (12, -45, 'mdfvw'), (21, -20, 'o'), (38, 15, 'ekqi')
INSERT INTO t1 (id, v, name) VALUES (16, 25, 'gdupe')
SELECT b + 6 AS al0 FROM t2 WHERE (c > c) AND (NOT (c IS NULL))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (34, -26, 'pgjg'), (24, -3, 'diac')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 11, NULL), (3, 3, 10, NULL)
UPDATE t2 SET n = n - 6 WHERE a IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v + 9, name = name || 'zms'
SELECT * FROM t1
DELETE FROM t3 WHERE NOT (NOT (s < 'beaub'))
UPDATE t1 SET v = v % 3, name = 'w' WHERE name >= name
UPDATE t3 SET s = s || 'ft' WHERE k + 2 <= 41
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -28, 'eb'), (3, 6, 27, 'ldkcm'), (5, 3, 50, 'af')
INSERT INTO t3 (k) VALUES (1), (9), (7)
SELECT * FROM t1 WHERE (NOT (name < name)) AND (name = name)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = c || 'd' WHERE (NOT (c IS NOT NULL)) AND (n > a)
UPDATE t1 SET name = name || 'krg', v = v + 2
UPDATE t1 SET name = 'ncbh', v = 2 WHERE name > name
SELECT name, name, v / 3 AS al2 FROM t1 WHERE NOT (name = 'bkzn')
SELECT c, n, c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'ghj'), (2, 3, 48, 'e')
INSERT INTO t3 (k, s) VALUES (27, 'tt'), (29, 'z')
INSERT INTO t3 (k, s) VALUES (12, NULL), (16, 'zf')
SELECT * FROM t2 WHERE c || 't' <= 'ogv'
INSERT INTO t1 (id, v, name) VALUES (20, 20, 'fxu')
UPDATE t2 SET n = n - 4 WHERE a + 5 <> 17
COMMIT
BEGIN
SELECT id % -3, id, v FROM t1 WHERE ((name || 'tbmym' < 'o') OR (v = 39)) AND ((v <> v) OR (name < name))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -44, 'npdzp')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -13, 'j'), (6, 2, 4, 'c'), (5, 6, -6, 'cgwgv')
INSERT INTO t1 (id, v, name) VALUES (8, 13, 'sc')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE NOT (NOT (n = b))
SELECT v - 6 AS al0, id AS al1, v FROM t1 WHERE NOT ((name >= name) OR (v - 3 <> 9))
UPDATE t3 SET s = 'tyf' WHERE 28 > 12
INSERT INTO t1 (id, v, name) VALUES (32, 27, 'idig')
SELECT * FROM t1 WHERE ((v <= id) OR ('ru' || name < 't')) OR (NOT (id + 5 > -50))
INSERT INTO t1 (id, v, name) VALUES (37, -48, 'nop'), (15, 24, 'qiex')
SELECT n + 7 AS al0, n FROM t2 WHERE c <> c
COMMIT
BEGIN
DELETE FROM t2 WHERE ((a <= b) AND (n > 10)) AND (NOT (c || 'yzqqz' <> 'xr'))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE ((name IS NOT NULL) AND (v = 27)) AND (NOT (name IS NULL))
SELECT * FROM t3 WHERE s > s
UPDATE t1 SET name = 'cbtny' WHERE 'i' || name <= 'b'
UPDATE t1 SET name = 'sxlm' WHERE name > name
INSERT INTO t1 (id, v, name) VALUES (-3, 49, 'ke'), (-3, 13, 'zdtln'), (21, 9, 'slzv')
UPDATE t1 SET name = name || 'trbui' WHERE (id - 1 >= 6) AND (v IS NOT NULL)
SELECT s FROM t3 WHERE ((s IS NOT NULL) OR (s > s)) AND ((s IS NULL) OR (k * 2 <> 30))
UPDATE t1 SET v = v % 3 WHERE NOT (NOT (id <> id))
UPDATE t2 SET c = 'ilx', n = -45
SELECT n FROM t2 WHERE NOT (b > n)
DELETE FROM t1
UPDATE t1 SET v = 2, name = name || 'b' WHERE (v > id) OR ((id >= 5) OR (-8 < 33))
COMMIT
BEGIN
UPDATE t1 SET name = name || 'mt', v = v % -3
COMMIT
UPDATE t3 SET s = 'fo' WHERE NOT (NOT (s <> s))
INSERT INTO t3 (k, s) VALUES (19, NULL), (2, 'lxdhb')
SELECT k - 1 AS al0 FROM t3 WHERE (NOT (k % 3 >= -6)) OR (NOT (k * 3 < 6))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 'gbp'), (30, 'ulgb')
INSERT INTO t1 (id, v, name) VALUES (33, 9, 'f')
DROP TABLE IF EXISTS t2
SELECT id, id, name FROM t1
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 17, 'w')
DROP TABLE IF EXISTS t1
SELECT s FROM t3 WHERE s < s
SELECT c FROM t2
UPDATE t1 SET name = name || 'feqm', v = -23
INSERT INTO t3 (k) VALUES (20), (7), (11)
SELECT s, k FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id + 1 AS al0 FROM t1 WHERE ((name IS NOT NULL) AND (id IS NULL)) AND (v + 1 <> 35)
ROLLBACK
UPDATE t2 SET n = n % 3, c = c || 'uq' WHERE ((c IS NOT NULL) AND (-43 = -6)) AND (c >= c)
BEGIN
SELECT c, n, a FROM t2 WHERE ((c >= c) AND (b <> b)) AND ((b > 23) AND (c > 'yswh'))
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (2, 'j'), (12, 'o')
UPDATE t2 SET n = n - 2, c = 'kyjh'
UPDATE t2 SET c = c || 'x', n = -5 WHERE NOT (b + 2 < -21)
INSERT INTO t3 (k, s) VALUES (15, 'lmfoe'), (15, 'ydtj'), (2, 'fbq')
COMMIT
BEGIN
UPDATE t2 SET n = n % -3, c = 'bkr' WHERE n IS NOT NULL
INSERT INTO t3 (k, s) VALUES (14, 'gulay'), (27, 'ho'), (6, NULL)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v % 3 WHERE (NOT (name = name)) AND ((id = id) OR (name <> name))
INSERT INTO t1 (id, v, name) VALUES (14, 14, 'zcuh')
COMMIT
SELECT 19 FROM t2 WHERE a + 1 > -5
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE name < name
INSERT INTO t3 (k, s) VALUES (16, 'l'), (22, 'f')
SELECT * FROM t3 WHERE 'kfjjf' || s > 'hgnfd'
UPDATE t3 SET s = s || 'rj' WHERE k <= 40
COMMIT
BEGIN
SELECT id, v % -3, name FROM t1
UPDATE t1 SET v = v + 1 WHERE (name > name) AND ((v IS NOT NULL) AND (33 >= -7))
SELECT * FROM t3
DELETE FROM t2 WHERE NOT ((b <> -11) OR (b = a))
UPDATE t1 SET name = 'qz', v = v - 8 WHERE NOT ((v IS NOT NULL) AND (id > 26))
SELECT k AS al0, s, k FROM t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT id AS al0 FROM t1 WHERE ((v IS NULL) AND (id IS NULL)) OR (NOT (name <> name))
SELECT id, name FROM t1 WHERE ((v >= id) AND (id <= 41)) OR ('et' || name = 'zqx')
DELETE FROM t3 WHERE k < k
UPDATE t1 SET v = v % 3
UPDATE t1 SET name = name || 'zjj' WHERE (v + 9 = 1) AND ((v >= v) AND (v >= -37))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (2, -49, 'joodb'), (6, NULL, 'tojvq'), (1, 15, 'csa')
UPDATE t1 SET v = v % 2, name = name || 'ww'
UPDATE t1 SET v = v + 9
INSERT INTO t3 (k) VALUES (23), (16), (26)
SELECT id + 5, v FROM t1 WHERE ('o' <> 'hbfs') AND (NOT (v IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 31, 'mdz'), (0, 2, 7, 'amvqh')
UPDATE t2 SET n = n % 2, c = c || 'hp' WHERE a IS NOT NULL
UPDATE t2 SET c = c || 'qgjs' WHERE NOT (NOT (a >= n))
SELECT * FROM t3 WHERE ((s > 'iiz') OR (k + 5 = 27)) OR (24 = -43)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE 'jd' || s = 'uy'
INSERT INTO t1 (id, v, name) VALUES (9, -12, 'cvnq')
DELETE FROM t3 WHERE (('rptr' || s = 'gb') OR (s IS NOT NULL)) OR ((k IS NOT NULL) OR (k = 32))
SELECT * FROM t2 WHERE b > a
SELECT s, s, s FROM t3 WHERE (s IS NOT NULL) OR (k >= k)
UPDATE t2 SET c = 'blb'
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -23, 'w'), (3, 6, -45, 'tue'), (6, 1, 1, 'y')
DELETE FROM t3 WHERE k = -35
UPDATE t2 SET c = 'i' WHERE (b IS NULL) OR ((c || 'nvrr' < 'puyj') AND (c <> c))
SELECT * FROM t3 WHERE NOT ((k * 2 = 27) OR (k >= k))
UPDATE t1 SET v = 3, name = name || 'hzt' WHERE 'zsm' || name <> 'qtw'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'kznfj'), (28, NULL)
UPDATE t3 SET s = 'hkjzu' WHERE ((s <> s) OR (k <= 14)) AND ((s <= s) OR (k >= k))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
UPDATE t1 SET name = 'xv', v = v + 8
INSERT INTO t1 (id, v, name) VALUES (21, 45, 'quiqr'), (26, 14, NULL), (2, 10, 'sl')
INSERT INTO t3 (k, s) VALUES (3, 'hrhja'), (3, 'epd')
UPDATE t3 SET s = s || 'cdvw' WHERE s >= s
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -20, 'a'), (2, 0, 20, 'qexoz'), (4, 1, NULL, 'p')
INSERT INTO t1 (id, v, name) VALUES (19, -3, 'ft'), (-3, -43, 'uoz'), (7, 26, 'mhn')
INSERT INTO t3 (k, s) VALUES (17, 'ks'), (7, 'ts'), (10, 'nj')
UPDATE t1 SET name = 'nqi'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 43, 'olu')
SELECT id + 3 AS al0 FROM t1 WHERE name || 'd' = 'f'
DELETE FROM t2 WHERE n + 3 > 4
INSERT INTO t3 (k) VALUES (21)
BEGIN
DELETE FROM t3 WHERE ((s IS NOT NULL) AND (k <= k)) OR ((k <> 18) OR (k >= k))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 34, 'qihdl')
INSERT INTO t3 (k, s) VALUES (2, 'hrq'), (28, 'lq')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = 30, name = name || 'r' WHERE id + 7 <= -28
DROP TABLE t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, NULL, 'v'), (1, 4, -38, 'be'), (6, 4, 40, NULL)
DELETE FROM t2 WHERE n <= a
SELECT s, s, s FROM t3 WHERE (k <> k) OR (NOT (k + 2 >= -5))
UPDATE t1 SET name = name || 'k' WHERE NOT (id - 5 >= 9)
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (19, NULL, 'nel'), (36, 11, 'tmi')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 22, 'evb'), (5, 1, -42, 'hca')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE (('bc' || s <> 'h') AND (k + 8 <= -44)) OR ((k IS NOT NULL) AND (k >= k))
UPDATE t2 SET c = c || 'j', n = 31 WHERE (NOT (c <= c)) AND (c IS NOT NULL)
SELECT b / 2, n, b FROM t2
COMMIT
SELECT n - 3 AS al0 FROM t2
BEGIN
INSERT INTO t1 (id, v, name) VALUES (13, NULL, 'roxyl'), (-4, 4, NULL), (37, -30, NULL)
INSERT INTO t3 (k) VALUES (5), (13), (25)
DELETE FROM t2 WHERE b <> b
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, NULL, 'mkzql')
INSERT INTO t1 (id, v, name) VALUES (20, -46, 'xjt'), (39, -20, 'htcpw'), (2, -17, 'ifzxy')
SELECT v, id, id FROM t1 WHERE (name <> name) AND ((id <= 4) OR (name IS NOT NULL))
SELECT * FROM t1 WHERE ((name IS NOT NULL) AND (name = name)) AND (NOT (name >= 'cr'))
COMMIT
BEGIN
DELETE FROM t1 WHERE (name || 'axr' <= 'xncbf') OR (NOT (name IS NOT NULL))
SELECT b, n AS al1 FROM t2 WHERE (a <> a) OR (n - 1 < 32)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (13), (0), (29)
UPDATE t2 SET n = -29 WHERE NOT (n > b)
SELECT * FROM t1
DELETE FROM t2 WHERE NOT (NOT (c IS NOT NULL))
SELECT * FROM t3 WHERE k <= 26
SELECT c, a / 2 AS al1, a + 7 AS al2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (17, -32, NULL)
SELECT v AS al0, name FROM t1
INSERT INTO t1 (id, v, name) VALUES (40, -48, NULL)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k FROM t3
DELETE FROM t2 WHERE c IS NULL
SELECT c FROM t2 WHERE NOT ((a + 8 < 31) OR (b >= 29))
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -40, 'wwzl')
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 8, 'pf')
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -19, 'ac'), (3, 0, 30, NULL), (2, 3, 29, 'pv')
ROLLBACK
DROP TABLE IF EXISTS t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v + 2 WHERE (name > name) OR ((name < name) AND (name = 'ikbo'))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -45, NULL), (1, 3, NULL, 'ifayr'), (6, 6, -36, 't')
INSERT INTO t1 (id, v, name) VALUES (-5, 3, 'gmoju'), (17, -4, 'zvl')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 31, 'ue'), (1, 5, 37, NULL), (2, 3, 1, 'rqjd')
COMMIT
SELECT c FROM t2 WHERE NOT (a > -38)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (36, -42, 'bmgnb'), (13, -43, 'kugb'), (-1, 0, 'sv')
DROP TABLE IF EXISTS t3
UPDATE t2 SET c = c || 'lpww', n = n - 4 WHERE 'nb' < 'tpnhw'
DELETE FROM t3
SELECT * FROM t2 WHERE b + 8 < 13
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (26), (0), (7)
SELECT * FROM t1 WHERE (name >= name) AND (id <> 37)
COMMIT
BEGIN
UPDATE t2 SET n = 40 WHERE n + 1 > 34
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 'kk')
DELETE FROM t3 WHERE ((s = s) AND ('kdyv' <= 'jytl')) AND ((k IS NOT NULL) OR (k + 3 = -14))
DELETE FROM t2 WHERE ((a = 9) AND (b < b)) AND (n + 3 > 4)
UPDATE t3 SET s = 'i' WHERE ((s > s) AND (k * 2 < 44)) OR ((s >= s) OR (s = s))
UPDATE t2 SET c = c || 'iyji' WHERE c <= c
INSERT INTO t3 (k, s) VALUES (23, 'ynkbe')
UPDATE t2 SET n = -3 WHERE ((c <> c) OR (n IS NOT NULL)) OR (a <= n)
UPDATE t3 SET s = 'g' WHERE s <> s
INSERT INTO t1 (id, v, name) VALUES (-1, NULL, NULL), (-4, NULL, NULL)
UPDATE t1 SET name = name || 'owgp' WHERE (NOT (name IS NULL)) OR (NOT (id IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -29, 'i')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE (c IS NOT NULL) AND ((b = n) AND (a <> n))
INSERT INTO t1 (id, v, name) VALUES (23, NULL, 'qca')
SELECT s, k - 3 AS al1 FROM t3 WHERE s = s
SELECT * FROM t2 WHERE NOT (c > c)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -14, 'pegvw'), (3, 1, 1, NULL)
UPDATE t1 SET v = v + 7, name = NULL
SELECT k AS al0, s, s FROM t3 WHERE (s || 'or' > 'rok') AND ((k + 8 <= 3) OR (k >= k))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT n + 8, c FROM t2 WHERE c || 'alwen' < 'ekqxj'
SELECT * FROM t1 WHERE (NOT ('jhd' || name > 'zztxa')) AND (name > name)
INSERT INTO t1 (id, v, name) VALUES (29, -1, 'yj'), (33, NULL, 'gylu')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a, b AS al1, b % 2 FROM t2 WHERE c >= c
INSERT INTO t3 (k, s) VALUES (25, 'cabp')
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'xr')
UPDATE t3 SET s = s || 'v' WHERE k < -43
SELECT * FROM t3 WHERE (k = k) OR (k * 3 > -21)
UPDATE t2 SET n = n - 5, c = c || 'nxrj'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
SELECT n AS al0, b AS al1 FROM t2 WHERE n IS NOT NULL
SELECT * FROM t2 WHERE NOT (c <> c)
DELETE FROM t1 WHERE id IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 7, NULL)
DELETE FROM t2 WHERE c <> 'zd'
INSERT INTO t3 (k, s) VALUES (16, 'kw'), (27, NULL)
COMMIT
BEGIN
SELECT v - 7 AS al0, v FROM t1 WHERE (id - 9 < -16) AND (name >= name)
UPDATE t1 SET v = v - 2
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -19, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -12, 'uz'), (2, 6, -19, 'udy')
UPDATE t1 SET v = v - 6, name = name || 'tp' WHERE NOT (id + 3 > -21)
UPDATE t3 SET s = s || 'l' WHERE k >= k
SELECT s, k, s FROM t3 WHERE ((s = s) AND (s IS NULL)) OR (NOT (k - 3 < 19))
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -18, 'y'), (0, 6, -17, 'ffoiu'), (0, 5, -45, 'y')
SELECT id AS al0, v, -42 AS al2 FROM t1 WHERE (id * 2 <= -20) OR (v <> v)
INSERT INTO t3 (k, s) VALUES (29, 'xbk'), (6, 'gdx')
UPDATE t1 SET v = 45 WHERE NOT (NOT (id IS NULL))
DELETE FROM t3 WHERE (NOT (s >= s)) AND (NOT (k < -48))
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 32, NULL), (6, 3, 0, NULL)
INSERT INTO t3 (k, s) VALUES (11, 'rr'), (25, 'e'), (8, 'q')
INSERT INTO t3 (k, s) VALUES (30, 'xvdu'), (1, NULL), (2, 'jyw')
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'i'), (34, -28, 'djor'), (31, -6, 'auto')
UPDATE t1 SET name = 'ue'
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -40, 'auh')
UPDATE t2 SET c = c || 'uo' WHERE (a + 6 >= -43) OR ((c IS NOT NULL) AND (c IS NULL))
UPDATE t1 SET name = NULL, v = v % 2 WHERE (name || 'fstk' = 'ibww') AND (NOT (v + 4 > 1))
UPDATE t2 SET c = c || 'qxopo', n = -33 WHERE c || 'u' = 'cv'
INSERT INTO t1 (id, v, name) VALUES (7, NULL, 'l')
INSERT INTO t3 (k, s) VALUES (18, 'dq'), (10, 'u'), (2, 'x')
INSERT INTO t3 (k, s) VALUES (24, 'ep')
ROLLBACK
BEGIN
UPDATE t2 SET c = c || 's' WHERE n - 8 <> -36
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'fc'), (5, 0, -20, 'fld')
UPDATE t1 SET v = v % 3, name = name || 'xxnyw' WHERE id % -3 = 19
UPDATE t2 SET c = c || 'b', n = n + 8
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -20, NULL), (6, 4, -27, 'rmdbv')
DELETE FROM t2 WHERE n IS NULL
SELECT name, id FROM t1 WHERE name >= name
INSERT INTO t3 (k, s) VALUES (9, 'jqy'), (10, 'vugks')
INSERT INTO t1 (id, v, name) VALUES (31, -32, 'sm')
UPDATE t2 SET n = 47, c = c || 'wsl' WHERE ((n + 1 < 48) OR (b IS NULL)) OR (NOT (n = a))
COMMIT
SELECT name, id + 3 AS al1 FROM t1 WHERE NOT (id <> v)
SELECT name, id FROM t1 WHERE ((v <= v) OR (name IS NOT NULL)) AND (NOT (name < name))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'iwpnn' WHERE k IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'yy'
SELECT k AS al0 FROM t3
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (11, -17, 'bfio')
DELETE FROM t3
UPDATE t2 SET n = n + 2, c = 'luntv' WHERE c IS NULL
SELECT n - 5 FROM t2
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = v % 7 WHERE (id >= -15) OR (NOT (name > name))
SELECT n + 5, a FROM t2 WHERE NOT (c IS NULL)
DELETE FROM t1 WHERE (-1 = 21) AND ((name || 'azce' = 'eef') OR (v * 2 <> -6))
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = v - 2, name = name || 'xuex' WHERE id + 5 <= 17
INSERT INTO t3 (k) VALUES (25), (20), (11)
UPDATE t2 SET c = 'fsnd', n = 13 WHERE (c > 'z') AND ((b >= -29) AND (c IS NOT NULL))
ROLLBACK
SELECT n / 3 AS al0, c FROM t2 WHERE c || 'igpaj' <= 'p'
INSERT INTO t1 (id, v, name) VALUES (40, -9, 'ox')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (35, 45, 'yy')
INSERT INTO t3 (k) VALUES (26), (26)
UPDATE t2 SET n = n - 4, c = c || 'avyej'
SELECT c, a, b FROM t2
INSERT INTO t1 (id, v, name) VALUES (1, 3, 'u')
DELETE FROM t3 WHERE NOT (k IS NULL)
INSERT INTO t3 (k, s) VALUES (2, 'rg')
INSERT INTO t3 (k, s) VALUES (6, 'w')
UPDATE t1 SET v = v + 6, name = 'h' WHERE (NOT (name <= 'hhdz')) OR (NOT (name IS NULL))
SELECT k AS al0, k, k / 7 FROM t3
INSERT INTO t1 (id, v, name) VALUES (16, -44, 'iivk')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 29, NULL), (0, 4, -24, 'xrwlk')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t3 (k) VALUES (18)
COMMIT
DROP TABLE t2
BEGIN
UPDATE t2 SET c = 'yre' WHERE ((c || 'iqrhe' > 'uahf') OR ('a' || c <> 'z')) AND (NOT (c > 'u'))
INSERT INTO t1 (id, v, name) VALUES (23, 37, 'axq'), (18, 29, 'axl'), (2, 32, 'g')
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -48, 'rt'), (3, 3, NULL, 'zeze')
INSERT INTO t1 (id, v, name) VALUES (14, -24, 'npu'), (11, 26, 'zabvc'), (23, -5, 'wlbmu')
DELETE FROM t3
ROLLBACK
BEGIN
UPDATE t1 SET v = v % 2, name = name || 'z' WHERE NOT ((v > -25) AND (id = -31))
UPDATE t2 SET c = 'd' WHERE ((a * 3 = 47) AND (n > -28)) OR (c >= c)
SELECT v - 1 FROM t1
DELETE FROM t2 WHERE 'aysa' || c > 'ticm'
SELECT id, v, v AS al2 FROM t1 WHERE v <> v
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (4, 34, NULL), (32, -26, 'omkx'), (28, -10, 'xsmac')
INSERT INTO t1 (id, v, name) VALUES (22, 50, 'eu'), (27, 16, 'nnfob'), (2, 6, 'ya')
SELECT b FROM t2 WHERE NOT (b IS NULL)
COMMIT
BEGIN
DELETE FROM t3
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET name = 'fwyhw' WHERE (v < 50) OR (-10 < -37)
INSERT INTO t1 (id, v, name) VALUES (31, -34, 'lif'), (10, 18, 'eblfn')
SELECT * FROM t1 WHERE id IS NULL
INSERT INTO t1 (id, v, name) VALUES (10, 7, 'st'), (16, 25, 'dhq')
SELECT * FROM t2 WHERE ((-42 > 13) AND (c = c)) AND (b >= 33)
UPDATE t1 SET v = 1, name = 'vnv'
DELETE FROM t3 WHERE (NOT (k <> k)) OR ((s IS NOT NULL) AND (s || 'c' < 'qgw'))
DELETE FROM t3 WHERE (k > -4) AND (NOT (k >= 1))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -47, 'oi'), (4, 6, -34, 'tnj'), (1, 4, 29, 'dm')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 31, 'ea')
SELECT s, s, k % 2 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (10)
SELECT id + 3, id % 3, v / 2 FROM t1 WHERE ((v = 37) AND (name <= name)) OR (id IS NULL)
DROP TABLE t3
INSERT INTO t1 (id, v, name) VALUES (23, -38, 'a'), (8, -6, 'qhpk'), (29, 38, 'omyzp')
SELECT a - 6 AS al0, c, c FROM t2 WHERE b - 8 >= 6
DELETE FROM t3
SELECT n % 3, c, n FROM t2
DELETE FROM t3 WHERE (NOT (k + 3 = -46)) OR (s <= s)
SELECT b FROM t2 WHERE NOT (NOT (c >= c))
UPDATE t2 SET c = c || 'spp', n = n % -3
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'bqvjx')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -5, 'pqts'), (0, 2, -22, 'wxg')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -21, 'okqgf'), (4, 6, 3, NULL)
INSERT INTO t3 (k, s) VALUES (30, 'ompk')
SELECT * FROM t3 WHERE NOT (k + 7 <= -47)
ROLLBACK
BEGIN
UPDATE t3 SET s = 'jybx' WHERE (NOT (s || 'pp' <> 'b')) AND (NOT (k IS NULL))
SELECT v FROM t1 WHERE v <> v
DROP TABLE IF EXISTS t3
INSERT INTO t3 (k, s) VALUES (24, 'bhejm'), (25, 'xw')
UPDATE t2 SET c = c || 'riehw', n = n + 6 WHERE c || 'napn' <> 'asqc'
INSERT INTO t3 (k, s) VALUES (0, 'an'), (5, 'pzrb')
COMMIT
INSERT INTO t3 (k, s) VALUES (19, NULL), (11, NULL), (23, 'u')
UPDATE t3 SET s = s || 'ntjho' WHERE k + 6 >= -35
BEGIN
DELETE FROM t1 WHERE name || 'ln' > 'juft'
DELETE FROM t1 WHERE ((v * 3 = -4) AND (name IS NOT NULL)) AND (name IS NULL)
UPDATE t1 SET name = name || 'safiy' WHERE name || 'uq' >= 'aitws'
SELECT k / 7, k + 3 FROM t3 WHERE ('vaf' || s = 'zipv') OR ((k >= k) OR (s IS NULL))
INSERT INTO t1 (id, v, name) VALUES (-4, -26, 'jhm'), (24, NULL, 'v')
DELETE FROM t3 WHERE ((k > -50) AND (k >= -12)) AND (s > s)
INSERT INTO t3 (k) VALUES (18), (16)
DELETE FROM t1 WHERE NOT ((id - 8 > -18) OR (v > -45))
COMMIT
INSERT INTO t3 (k, s) VALUES (30, 'xdcz'), (8, 'uxmj')
INSERT INTO t1 (id, v, name) VALUES (9, -5, NULL), (-4, -23, 'nprkl'), (21, NULL, NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t2 WHERE (c <= c) OR ((a + 8 >= -46) OR (c > 'oiajd'))
INSERT INTO t3 (k, s) VALUES (21, 'suzgk')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k) VALUES (4)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 22, 't'), (3, 3, NULL, 'atxrk'), (3, 4, -24, 'dzvyo')
BEGIN
SELECT -27 AS al0, n FROM t2 WHERE b = -13
UPDATE t3 SET s = 'cluc' WHERE (k - 4 < 26) OR (k * 3 < -45)
SELECT v FROM t1 WHERE NOT ((name = name) AND (v > id))
UPDATE t3 SET s = 'tgg' WHERE k IS NOT NULL
DELETE FROM t2
UPDATE t2 SET n = n % 7, c = 'g' WHERE (NOT (b + 8 <> 13)) AND (NOT (b % 3 > -34))
INSERT INTO t1 (id, v, name) VALUES (24, -5, 'hgn'), (25, -27, 'nzqey'), (12, 5, 'ulp')
INSERT INTO t1 (id, v, name) VALUES (26, 18, 'ga')
UPDATE t1 SET name = name || 'zq' WHERE (NOT (name IS NULL)) OR (NOT (25 < 6))
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -36, 'zlx'), (3, 5, -40, 'awl')
COMMIT
SELECT k - 6 AS al0, k AS al1 FROM t3 WHERE ((k * 3 < -40) AND (s >= s)) AND (k <= -32)
SELECT k, k AS al1, k + 9 AS al2 FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'laxdq', n = n + 8 WHERE (b >= -5) OR ((n IS NOT NULL) AND (c > c))
INSERT INTO t1 (id, v, name) VALUES (34, -50, 'eoyc'), (1, -9, 'qfeq'), (35, NULL, 'zakas')
SELECT c FROM t2
UPDATE t3 SET s = s || 'ezjuu' WHERE NOT ((s > s) OR (k - 4 < -44))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 48, 'ivvyj')
DELETE FROM t1
SELECT * FROM t1 WHERE (name IS NOT NULL) AND ((v IS NULL) OR (name IS NULL))
DELETE FROM t3 WHERE s || 'z' < 'bk'
DELETE FROM t1 WHERE ((v = 8) OR (name = name)) AND (('lniit' || name < 'xj') AND (id + 9 <> 46))
UPDATE t2 SET c = 'gmxz' WHERE ((a = 6) OR (a = 39)) AND (c = c)
INSERT INTO t3 (k, s) VALUES (9, 'gq')
UPDATE t3 SET s = 'we' WHERE ((k <= k) OR (s || 'bdxg' < 'wwyc')) AND ((k <= 28) AND (s >= s))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'q' WHERE NOT (k * 2 = 22)
DELETE FROM t2
INSERT INTO t3 (k) VALUES (8)
UPDATE t2 SET n = n - 6, c = c || 'y'
COMMIT
BEGIN
UPDATE t2 SET n = n + 3, c = c || 'k' WHERE a <= a
SELECT v, name FROM t1 WHERE name IS NOT NULL
SELECT s, k AS al1 FROM t3 WHERE ('whueq' = 'xr') AND ((s <> s) AND (k > k))
SELECT a AS al0 FROM t2 WHERE (('lnp' < 'pzn') AND (c IS NOT NULL)) OR ((c || 'en' >= 'd') OR (b <= 30))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 5, NULL), (0, 1, 8, 'o')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 6, 'tc'), (2, 5, -47, 'jpp'), (4, 3, 36, 'ownr')
UPDATE t3 SET s = s || 'd'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, -6, 'qkef'), (2, 23, 'khn'), (14, -6, 'lygrd')
SELECT * FROM t1 WHERE v >= -30
SELECT n % 3 AS al0, b % 2 FROM t2 WHERE (b <> 18) OR (n < n)
UPDATE t1 SET v = v + 6 WHERE (name IS NULL) AND (('h' || name <> 'h') AND (id >= v))
SELECT 2 AS al0, name FROM t1 WHERE (NOT ('p' < 'e')) AND (v IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (9, 'pd')
COMMIT
BEGIN
DELETE FROM t3 WHERE ((k IS NULL) OR (k * 2 <= 31)) OR (s < s)
UPDATE t1 SET name = 'iugi' WHERE v <> v
DELETE FROM t1 WHERE ((name || 'du' <= 'rqn') AND (name >= name)) OR ('uemtr' <= 'fnjq')
INSERT INTO t3 (k, s) VALUES (26, 'obav'), (7, 'd'), (21, 'tk')
UPDATE t1 SET name = 'xrrt' WHERE v <= id
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-2, NULL, 'wh')
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, -21, 'g')
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (31, -38, 'zfcz'), (34, -5, NULL), (27, 37, 'oxph')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, NULL), (6, 0, 2, 'apj'), (4, 6, 4, 'nd')
UPDATE t2 SET c = 'ntjl', n = 46 WHERE ((a <= a) AND (c > c)) AND (c IS NULL)
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (24, 'fdi'), (6, 's'), (29, 'wyjr')
UPDATE t3 SET s = s || 'twtj'
SELECT name FROM t1 WHERE NOT (('brcvd' || name < 'smevx') OR (name <> name))
INSERT INTO t1 (id, v, name) VALUES (0, 40, 'msag'), (21, 43, 'zfn'), (1, 49, 'qmg')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 25, 'dpai')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (11, 3, NULL)
UPDATE t1 SET v = -26, name = name || 'qtjq'
DELETE FROM t3
UPDATE t1 SET name = name || 'if' WHERE NOT (id IS NOT NULL)
UPDATE t3 SET s = s || 'pl' WHERE k < k
SELECT k + 2 AS al0, s FROM t3
UPDATE t1 SET name = name || 't', v = -49 WHERE v <= 2
UPDATE t2 SET n = -49, c = 'iqovo' WHERE 'ctqfi' <> 'qof'
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'caz' WHERE NOT ((k < -10) AND (s <= s))
SELECT * FROM t3 WHERE NOT (k <= -48)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -33, 'hm')
INSERT INTO t3 (k) VALUES (24), (30)
INSERT INTO t1 (id, v, name) VALUES (1, NULL, NULL), (35, -29, 'mlfb')
DELETE FROM t2 WHERE ((c || 'pmt' = 'r') AND (n >= n)) OR (NOT (10 <> 18))
SELECT a % 7, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (18, 45, 'lm')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE v IS NULL
INSERT INTO t1 (id, v, name) VALUES (40, -39, 'rtst'), (37, 36, 'hc')
ROLLBACK
BEGIN
UPDATE t2 SET n = n % 3 WHERE c IS NOT NULL
INSERT INTO t3 (k, s) VALUES (2, 'e'), (20, 'fx')
UPDATE t1 SET name = name || 'nqv' WHERE NOT (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -4, 'nrddf'), (3, 3, 8, 'xb')
DELETE FROM t3 WHERE s = s
UPDATE t3 SET s = 'wd' WHERE k >= 29
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 'fv'), (14, -15, 'o')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -46, 'xcwt'), (1, 5, 46, 'pgxol'), (5, 5, NULL, 'svtzn')
SELECT s, s, k FROM t3 WHERE (NOT (s < 'xo')) AND ((k <= -24) OR (s > 'siu'))
UPDATE t3 SET s = s || 'r'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, -24, 'zjprj')
INSERT INTO t1 (id, v, name) VALUES (17, -14, 'jsa'), (40, 20, 'x'), (5, -5, 'uehgc')
SELECT name, id, v + 1 AS al2 FROM t1
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (11, 'cmrj'), (16, 'vj')
UPDATE t3 SET s = s || 'orxt'
SELECT * FROM t3 WHERE NOT ((k + 1 <> -5) OR (s <= s))
SELECT v + 9, v + 9 AS al1 FROM t1
UPDATE t1 SET name = name || 'giwhm' WHERE v - 3 > 40
INSERT INTO t1 (id, v, name) VALUES (25, -14, 'dgyim'), (39, 20, 'puvh')
INSERT INTO t3 (k, s) VALUES (4, 'd'), (1, NULL), (23, 'wkas')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE (k > -47) AND (('k' <= 'xxl') OR (s <> s))
INSERT INTO t1 (id, v, name) VALUES (28, -18, 'qhg')
SELECT id, id, name FROM t1
COMMIT
SELECT id AS al0, v - 7 FROM t1 WHERE id > -34
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE c IS NOT NULL
SELECT * FROM t2 WHERE (NOT (b % -3 = 29)) OR (NOT (c < c))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'rilpz'), (20, 'cp'), (0, 'tmboh')
UPDATE t3 SET s = 'gge' WHERE s > s
UPDATE t3 SET s = s || 'uje' WHERE (NOT (k <> -40)) OR ((k IS NOT NULL) OR (k > k))
SELECT v AS al0 FROM t1
INSERT INTO t3 (k, s) VALUES (18, 'crm')
UPDATE t3 SET s = 'hya'
DELETE FROM t3 WHERE 'eos' || s >= 'okf'
UPDATE t3 SET s = s || 'pojn' WHERE ((s >= s) OR (s > s)) OR (s IS NULL)
SELECT name FROM t1 WHERE (v > -50) OR ((name || 'ajsaf' > 'vh') OR (v <> 9))
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -21, NULL), (6, 6, -18, NULL)
DELETE FROM t3 WHERE (k IS NOT NULL) AND ((s IS NULL) AND (s IS NOT NULL))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, -6, 'awdyq'), (5, NULL, 'hbkth'), (22, 43, 'nfda')
INSERT INTO t1 (id, v, name) VALUES (23, 20, 'azd'), (-1, -7, 'psjtm')
ROLLBACK
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
UPDATE t3 SET s = s || 'v' WHERE (k > k) OR (NOT (s = 'vd'))
UPDATE t2 SET n = n - 8 WHERE c || 'u' > 'nt'
INSERT INTO t3 (k) VALUES (8), (4), (19)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b / -3 AS al0, n + 6 AS al1, n / 3 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 18, NULL)
INSERT INTO t3 (k, s) VALUES (1, 'hqtd'), (5, 'zmarf')
UPDATE t1 SET v = v - 3, name = 'eon' WHERE v IS NULL
INSERT INTO t1 (id, v, name) VALUES (26, 13, 'c'), (19, -8, 'hxoeh')
SELECT id FROM t1 WHERE ('tjst' <> 'lu') AND ((id % -3 > -2) AND (v IS NULL))
UPDATE t1 SET name = name || 'crdq', v = -23
DELETE FROM t1 WHERE v > 19
UPDATE t2 SET c = c || 'zpxbr' WHERE (n < a) OR ((n > a) AND (b + 5 >= 45))
INSERT INTO t1 (id, v, name) VALUES (9, -26, NULL), (5, 8, 'jobzp')
DELETE FROM t2 WHERE n % 2 <= 0
UPDATE t2 SET c = c || 'cv', n = n - 6
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT a, a, c FROM t2 WHERE NOT (NOT (c || 'zzo' > 'xg'))
SELECT * FROM t3 WHERE s || 'a' > 'qpep'
DROP TABLE IF EXISTS t3
SELECT c, a FROM t2
UPDATE t2 SET n = n + 7 WHERE ((n - 8 < -44) OR ('stni' || c >= 'aqmn')) OR (a + 9 >= 15)
SELECT * FROM t2 WHERE NOT (n IS NULL)
SELECT k FROM t3 WHERE k IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'oxi'), (5, 0, 26, 'tkh')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE v % 7 <= 3
DELETE FROM t3 WHERE s = s
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id + 5, v, v FROM t1 WHERE ((name <= 'dj') OR (name IS NOT NULL)) OR ((id = id) AND (id >= -8))
INSERT INTO t3 (k, s) VALUES (20, 'o'), (16, 'icbc')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2 WHERE (NOT (b + 5 >= -5)) AND ((-35 > 44) AND (a + 8 <> 37))
UPDATE t3 SET s = 'ly' WHERE s >= s
DELETE FROM t3 WHERE (s >= s) AND (NOT (s IS NULL))
UPDATE t1 SET v = 3 WHERE (NOT (name < name)) AND ((v IS NULL) OR (name <= name))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 19, NULL), (3, 3, 42, 'hazt')
SELECT * FROM t2 WHERE NOT ((c IS NULL) AND (c || 'dl' > 'w'))
UPDATE t1 SET v = v - 3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (-4, -3, 'co')
UPDATE t2 SET n = n - 7, c = c || 'i'
SELECT * FROM t2 WHERE NOT (n - 6 <= -18)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t1 WHERE (name = name) AND (v > id)
UPDATE t2 SET n = n - 8, c = c || 'ob'
DELETE FROM t1 WHERE NOT (NOT (name <> name))
INSERT INTO t1 (id, v, name) VALUES (16, 39, 'e'), (23, -29, 'fs')
ROLLBACK
BEGIN
SELECT id, v % 3 AS al1 FROM t1 WHERE ((v % 7 <> 50) AND (-50 <> 7)) AND (v <> id)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -40, 'a'), (4, 3, 17, 'xsi'), (4, 4, 8, 'ttwh')
BEGIN
SELECT b FROM t2 WHERE c || 'yambi' <= 'f'
DELETE FROM t3 WHERE ((s || 'etak' <= 'o') AND (k > -50)) AND (('utjla' || s <= 'chhkz') AND (s IS NOT NULL))
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 38, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3
DELETE FROM t3 WHERE s < s
SELECT name, v AS al1, id AS al2 FROM t1 WHERE v <> -47
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (1, 'ta'), (20, 'zl')
INSERT INTO t3 (k, s) VALUES (23, 'zpre'), (1, 'xnmwq')
INSERT INTO t3 (k, s) VALUES (10, 'jo')
DELETE FROM t2
SELECT k, k % 7 FROM t3 WHERE (k = -29) AND (-9 < 32)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT name FROM t1 WHERE -27 <= -11
UPDATE t3 SET s = s || 'yy' WHERE (NOT (k IS NOT NULL)) OR (k <= k)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT v AS al0, id, v % -3 AS al2 FROM t1 WHERE -11 > -2
DELETE FROM t1
SELECT * FROM t1 WHERE ((name || 'p' <> 't') AND (v > id)) OR (id IS NULL)
UPDATE t1 SET v = v + 3 WHERE (NOT (name <= name)) AND (v + 7 > 27)
INSERT INTO t1 (id, v, name) VALUES (38, -18, 'rl')
COMMIT
DELETE FROM t2 WHERE NOT (b + 3 <= 20)
UPDATE t1 SET v = v + 3, name = name || 'xdr'
BEGIN
INSERT INTO t3 (k, s) VALUES (24, NULL), (17, 'v')
SELECT v FROM t1 WHERE NOT (-41 >= 35)
UPDATE t1 SET v = v + 8 WHERE name <= 'pxiw'
SELECT a AS al0, a + 4, a FROM t2
UPDATE t2 SET n = n + 2 WHERE ((c <= c) OR (c >= c)) OR (c <= c)
COMMIT
UPDATE t1 SET name = 'zv', v = v - 5 WHERE ((name <= name) AND (v IS NOT NULL)) AND (name = name)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'hoyio'), (1, 'u')
UPDATE t2 SET c = c || 'lfl', n = 16 WHERE NOT (b = 1)
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -8, 'l'), (6, 3, 23, 'p'), (0, 0, NULL, 'ofp')
DELETE FROM t1 WHERE NOT ((id + 6 < 16) OR (v > v))
ROLLBACK
BEGIN
DELETE FROM t1
UPDATE t1 SET name = 'klr' WHERE (id > id) OR (id <> -44)
DELETE FROM t2 WHERE b + 1 = -29
SELECT id % 7, v % 2 AS al1, id % -3 AS al2 FROM t1 WHERE (v - 9 >= 47) OR ('kpqsv' || name <= 'f')
UPDATE t1 SET v = v + 9, name = 'tnjch'
SELECT k / 7, k AS al1, k % -3 FROM t3 WHERE NOT (k - 9 < -26)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 31, 'o'), (6, 0, -6, 'f')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE k = 8
INSERT INTO t3 (k) VALUES (18)
COMMIT
BEGIN
UPDATE t3 SET s = 'bcv' WHERE s = s
UPDATE t2 SET n = -41, c = 'l' WHERE NOT ((n <= n) OR (c IS NOT NULL))
UPDATE t1 SET v = 41, name = name || 'p' WHERE NOT (name IS NOT NULL)
UPDATE t2 SET n = n + 2, c = NULL
UPDATE t2 SET n = n + 8 WHERE (b < b) AND ((n > -23) OR (a <> 49))
SELECT * FROM t3
INSERT INTO t3 (k) VALUES (27), (26), (22)
INSERT INTO t1 (id, v, name) VALUES (30, -14, 'vlvm')
INSERT INTO t3 (k, s) VALUES (30, 'sdt')
UPDATE t1 SET name = NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = 'url', n = n % 7 WHERE c = 'axzkf'
SELECT s FROM t3 WHERE s || 'plxf' >= 'q'
SELECT * FROM t3 WHERE NOT (NOT (k % 7 > -15))
SELECT n + 8 AS al0 FROM t2
UPDATE t2 SET n = n + 1, c = 'kqkjn' WHERE c IS NOT NULL
DELETE FROM t3
SELECT s, s FROM t3
UPDATE t1 SET name = name || 'j', v = v % 3 WHERE NOT (NOT (v - 2 <> -28))
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 39, 'rur'), (3, 2, -49, 'b'), (6, 2, NULL, 'ag')
SELECT * FROM t3 WHERE ((k - 5 > 3) OR (s || 'qay' > 'j')) AND (NOT (s = s))
SELECT * FROM t3 WHERE ((k + 2 <> 37) AND (k IS NULL)) AND ((k > 0) OR (k + 4 <> 43))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -17, 'vuxne'), (2, 0, NULL, NULL)
UPDATE t3 SET s = 'os' WHERE 46 <= 26
UPDATE t1 SET name = name || 'fj'
INSERT INTO t1 (id, v, name) VALUES (24, 35, 'icut'), (6, NULL, 'o'), (15, 6, 'wmyd')
SELECT k, k - 4 AS al1, k AS al2 FROM t3 WHERE (s >= s) OR (s = s)
DELETE FROM t1 WHERE (NOT (id > v)) OR (34 = -11)
SELECT n FROM t2 WHERE NOT ((c < 'nvva') OR (c <> 'ecv'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, 46, 'ahhp'), (19, -36, 'blo')
SELECT c, c, c FROM t2
DELETE FROM t1 WHERE 16 = 47
SELECT k AS al0, k + 7 AS al1, k / 2 FROM t3 WHERE k >= k
UPDATE t1 SET name = 'd', v = v % 2
SELECT k / 7 AS al0, k - 4 AS al1, 11 AS al2 FROM t3
INSERT INTO t1 (id, v, name) VALUES (14, 50, NULL), (17, 44, 'btfyu')
INSERT INTO t1 (id, v, name) VALUES (6, 31, 'ksr'), (5, NULL, 'dwgxt'), (13, 4, 'e')
INSERT INTO t3 (k, s) VALUES (26, 'sz')
UPDATE t2 SET n = n % 7 WHERE (b IS NULL) AND (c IS NOT NULL)
SELECT k, s, s FROM t3 WHERE (NOT (k < k)) AND (k IS NOT NULL)
DELETE FROM t2
COMMIT
BEGIN
SELECT b AS al0 FROM t2
DELETE FROM t3 WHERE (NOT (k - 7 <> -15)) OR (s <> s)
SELECT k AS al0, s, k / 7 FROM t3
UPDATE t2 SET n = 45, c = 'pafgd' WHERE NOT ((c IS NOT NULL) AND (n - 7 < -41))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v + 9, name = name || 'ubuph'
UPDATE t3 SET s = 'rgv'
UPDATE t3 SET s = s || 'fd'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (33, -37, NULL), (27, -34, 'y')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT s FROM t3 WHERE k + 9 <= 21
UPDATE t2 SET n = n % -3 WHERE n * 2 >= 50
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -28, 'myot'), (0, 0, 31, 'ke')
DELETE FROM t3 WHERE k % 2 <> -27
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 'l'), (32, 34, 'luui'), (-3, -33, 't')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 34, 'rkdsk'), (5, 2, -35, 'chvy'), (5, 0, -42, 'gk')
INSERT INTO t3 (k, s) VALUES (4, 'h'), (23, 'ny'), (12, NULL)
DELETE FROM t3
SELECT s, k / 3 AS al1, s FROM t3 WHERE (NOT (k >= k)) AND (NOT (k + 1 <= -11))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 2, 'e'), (3, 4, -22, 'vhbh'), (0, 5, -14, 'h')
UPDATE t2 SET c = c || 'vky', n = 36 WHERE c IS NOT NULL
COMMIT
DELETE FROM t2 WHERE a <= -12
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, -5, 'x'), (16, -40, 'zj')
INSERT INTO t1 (id, v, name) VALUES (-4, 10, 'w'), (16, 28, 'idkyg'), (22, -8, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT a + 3 AS al0, n AS al1 FROM t2 WHERE c >= 'njlmk'
DELETE FROM t3 WHERE (('vxhko' <= 'vzsg') AND (k IS NOT NULL)) OR ((s <> s) OR (k <> -4))
INSERT INTO t1 (id, v, name) VALUES (26, -20, 'pvn'), (25, -15, 'xyxg')
UPDATE t2 SET n = n % 2 WHERE ('rkod' < 'gddrb') AND (c || 'wzjsg' > 's')
SELECT c, a FROM t2 WHERE ((b >= -20) OR (c <= 's')) OR (NOT (n <> 24))
SELECT * FROM t2 WHERE (b <> n) AND (NOT (c IS NOT NULL))
SELECT * FROM t3 WHERE NOT ((k IS NOT NULL) OR ('cv' > 'y'))
UPDATE t1 SET name = name || 'rftt' WHERE (v % 7 = -14) OR (name <> name)
COMMIT
UPDATE t1 SET name = name || 'zojz' WHERE name > name
BEGIN
UPDATE t2 SET c = 'cceu', n = n % 3
INSERT INTO t1 (id, v, name) VALUES (16, 11, 'ztp')
SELECT * FROM t3
DROP TABLE t1
SELECT b, n AS al1 FROM t2 WHERE NOT (a * 2 < 49)
COMMIT
BEGIN
DELETE FROM t3 WHERE k >= k
SELECT id AS al0, v, v + 5 AS al2 FROM t1
INSERT INTO t1 (id, v, name) VALUES (39, -48, 'i')
INSERT INTO t1 (id, v, name) VALUES (32, 4, 'p'), (-5, 36, 'ovpr'), (24, 11, 'srq')
UPDATE t1 SET name = 'ohfzx' WHERE (v + 2 = -16) OR ((id IS NULL) OR (name IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -47, 'sy'), (3, 0, -32, 'k')
SELECT v + 7 AS al0 FROM t1
SELECT name, v - 7 AS al1, id FROM t1
INSERT INTO t3 (k, s) VALUES (0, 'mn'), (15, 'ufyr')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = c || 'xyni' WHERE c < c
SELECT * FROM t1 WHERE (v IS NULL) AND (v > id)
UPDATE t2 SET c = c || 'gdzf', n = n % 3
COMMIT
SELECT k, k AS al1, k / 2 FROM t3 WHERE k IS NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, k % 3 AS al1 FROM t3
SELECT k, k FROM t3 WHERE k IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, s FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 17, 'zcgd')
UPDATE t3 SET s = 'y' WHERE k > -50
SELECT 12 AS al0, name, id AS al2 FROM t1 WHERE name >= name
SELECT a + 4 AS al0, c FROM t2 WHERE b * 3 >= -7
INSERT INTO t1 (id, v, name) VALUES (27, -5, 'grpxu')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -34, NULL)
UPDATE t2 SET n = n - 8, c = 'mpltb' WHERE (b = 15) AND ((c >= c) AND (n <= -14))
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -5, 'vnziz'), (6, 4, 46, 'bkl')
INSERT INTO t1 (id, v, name) VALUES (19, 50, 'iu')
UPDATE t3 SET s = 'smnn' WHERE k IS NOT NULL
SELECT name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'zyio'), (0, 3, 23, 'e'), (4, 3, -5, NULL)
INSERT INTO t1 (id, v, name) VALUES (1, 20, 'olc')
UPDATE t3 SET s = s || 'efn' WHERE ('mse' || s > 'tu') OR (s > s)
SELECT v FROM t1 WHERE (v * 3 > -16) OR (NOT (id - 1 <= -8))
COMMIT
BEGIN
SELECT * FROM t1 WHERE (name < name) OR ((id > 16) OR (id IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 46, 'eop'), (6, 2, NULL, 'cpjf')
INSERT INTO t3 (k, s) VALUES (28, 'wdlrh')
INSERT INTO t3 (k, s) VALUES (0, 'jzo'), (14, 'ku'), (3, 'h')
DELETE FROM t1 WHERE NOT (v IS NULL)
SELECT id FROM t1 WHERE (-36 <> 4) AND (('offx' <= 'u') AND ('blwlw' > 'ncv'))
INSERT INTO t1 (id, v, name) VALUES (-2, -37, 'jmnd')
INSERT INTO t1 (id, v, name) VALUES (36, 32, 'zjx'), (26, 32, 'oo'), (14, -31, 'fz')
COMMIT
BEGIN
SELECT * FROM t2 WHERE b <= a
SELECT n FROM t2 WHERE (c IS NULL) AND (b < -25)
UPDATE t1 SET v = -35, name = name || 'sjzl'
DELETE FROM t2 WHERE c IS NULL
INSERT INTO t3 (k, s) VALUES (26, 'zkngu'), (19, 'kh')
UPDATE t3 SET s = s || 'cytd'
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -36, 'tk'), (2, 1, 26, 'mj'), (6, 5, -37, 'ddcyy')
INSERT INTO t1 (id, v, name) VALUES (3, -30, 'qe'), (-2, -11, NULL), (28, 4, 'krp')
SELECT * FROM t2 WHERE ((c IS NOT NULL) OR (c >= c)) AND ((a = a) OR (n IS NULL))
INSERT INTO t1 (id, v, name) VALUES (26, -34, 'c'), (11, -36, 'yi'), (9, 3, 'q')
COMMIT
DELETE FROM t3
BEGIN
UPDATE t2 SET c = c || 'tq' WHERE (a <> n) AND (NOT (14 < -14))
UPDATE t2 SET c = c || 'b' WHERE n IS NOT NULL
SELECT * FROM t1 WHERE name IS NOT NULL
SELECT s, k / 3, k FROM t3
SELECT k FROM t3 WHERE ((s > s) AND (s = s)) AND (k IS NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT b FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -26, 'mc'), (2, 1, 11, 'cfac')
INSERT INTO t3 (k) VALUES (25), (18), (10)
COMMIT
INSERT INTO t3 (k, s) VALUES (17, 'aqsf')
BEGIN
SELECT k AS al0, k % 2 AS al1 FROM t3 WHERE k >= 46
UPDATE t2 SET n = n - 7, c = 'sun' WHERE NOT (c <= c)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (12, 19, 'gm'), (-4, 23, 'mjta'), (-2, NULL, 'wbhm')
INSERT INTO t3 (k, s) VALUES (17, 'l'), (0, NULL)
SELECT k, s FROM t3 WHERE (k >= k) OR (('ije' || s <> 'khiz') OR (k IS NULL))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (14, 'bedn')
UPDATE t3 SET s = 'qh'
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 34, 'm'), (4, 4, NULL, 'enxbq'), (3, 6, NULL, 'bdq')
DELETE FROM t1 WHERE NOT (NOT (id * 3 >= -9))
DELETE FROM t2 WHERE 29 < -24
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, NULL, 'qcxi'), (5, 3, -40, 'x'), (1, 4, -29, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (40, 9, 'rp'), (13, -33, 'q')
DELETE FROM t3 WHERE s IS NOT NULL
SELECT a + 2, a AS al1, a AS al2 FROM t2 WHERE a <= a
UPDATE t2 SET n = n + 3, c = 'cd' WHERE (n >= 1) OR ((n < a) AND (a + 4 <= 6))
INSERT INTO t1 (id, v, name) VALUES (19, 50, 'vvhhp'), (11, 32, 'ybfh'), (30, -27, 'mbbih')
BEGIN
UPDATE t2 SET c = c || 'fjlf', n = n % 7
SELECT * FROM t1
COMMIT
BEGIN
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 15, 'mxexm'), (5, 1, -32, 'xgk'), (2, 4, -39, 'j')
DELETE FROM t2 WHERE n IS NULL
COMMIT
DROP TABLE IF EXISTS t1
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 4, NULL), (1, 4, -23, 'm')
SELECT v + 4 AS al0, 5 AS al1, id AS al2 FROM t1 WHERE name <= name
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT k, k + 5, k FROM t3 WHERE (k * 3 >= 29) OR (k <= -41)
SELECT * FROM t1 WHERE id < -23
DELETE FROM t1
UPDATE t1 SET v = v + 5, name = name || 'gcqb' WHERE 27 <= -13
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-4, 34, 'cfbde'), (39, -27, 'wfzet'), (32, 10, 'flxnz')
UPDATE t2 SET c = 'zwbbg' WHERE c IS NOT NULL
BEGIN
UPDATE t3 SET s = 'ihwf' WHERE (k % -3 <= -32) AND (k * 2 <= -10)
SELECT b FROM t2 WHERE (-32 > -28) AND (a IS NOT NULL)
SELECT s, k % 2, k FROM t3
DELETE FROM t2 WHERE c <> 'uztc'
SELECT v AS al0, name, id % 2 AS al2 FROM t1 WHERE ((id <> v) OR (v <= 32)) OR (('rdj' || name <> 'ey') OR (name > 'lordy'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 39, 'do'), (0, 2, NULL, 'ordz'), (3, 4, 49, 'pt')
SELECT s FROM t3
SELECT a + 2 AS al0, b AS al1, c FROM t2 WHERE ((a - 3 >= 21) AND ('svlj' || c = 'ktnd')) AND (n > -26)
COMMIT
BEGIN
UPDATE t3 SET s = s || 'mcw' WHERE NOT (s IS NULL)
SELECT * FROM t2 WHERE NOT (c || 'vh' <= 'jls')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t3 WHERE k > k
INSERT INTO t1 (id, v, name) VALUES (26, 32, 'k')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 38, 'gadv')
SELECT n + 9 AS al0 FROM t2 WHERE c = c
COMMIT
BEGIN
SELECT a AS al0 FROM t2 WHERE ((n IS NULL) AND (c IS NULL)) OR ((b <> a) OR (n < a))
UPDATE t2 SET c = 'lvx', n = n % 2 WHERE NOT (NOT (n <> 15))
INSERT INTO t1 (id, v, name) VALUES (29, -36, 'fwcct')
SELECT k, s, k FROM t3 WHERE k * 3 <= 0
DELETE FROM t1 WHERE id - 5 = 42
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -25, 'iiubi'), (1, 5, NULL, 'wc'), (1, 1, -46, 'gr')
UPDATE t2 SET c = 'yzqct'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -12, 'loy')
INSERT INTO t3 (k) VALUES (28), (7), (10)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 29, 'gybto')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 27, 'jmu')
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'fn'), (6, 1, 14, 'l'), (1, 2, NULL, 'o')
SELECT id + 5, id AS al1, id AS al2 FROM t1 WHERE (name <> 'oqrh') AND ((v IS NULL) AND (name <= name))
DELETE FROM t3 WHERE NOT (NOT (4 <> -35))
SELECT * FROM t3 WHERE s > s
INSERT INTO t3 (k, s) VALUES (12, 'eq'), (18, 'ee')
SELECT k, k + 9 AS al1 FROM t3 WHERE ((k > k) OR (k * 3 <> 36)) AND ((-12 < -13) AND (k * 3 > 37))
INSERT INTO t1 (id, v, name) VALUES (19, -5, 'm'), (28, 21, 'bzsna'), (-5, NULL, 'ja')
UPDATE t3 SET s = 'sny' WHERE (-19 = 20) AND (NOT (s < s))
UPDATE t2 SET c = 'qevqp', n = n - 8 WHERE ((n * 3 <= 40) OR (c < 'mfdv')) OR (b <> 44)
SELECT k / 3, k FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, NULL, 'lprg'), (6, 1, -37, 'uhhll'), (6, 4, -46, 'bkjf')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t3 SET s = 'll'
INSERT INTO t3 (k, s) VALUES (25, 'hwbc')
INSERT INTO t1 (id, v, name) VALUES (24, 28, NULL), (39, 10, 'xc')
UPDATE t3 SET s = 'il' WHERE (s IS NOT NULL) AND ('mofcj' || s <= 'hhlt')
SELECT * FROM t2 WHERE b IS NULL
SELECT k FROM t3 WHERE (k + 1 > 34) OR (k > 19)
DELETE FROM t3 WHERE k = k
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (26, 'v'), (30, 'ehvp')
INSERT INTO t3 (k, s) VALUES (11, 'u')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 22, 'r')
INSERT INTO t3 (k, s) VALUES (7, 'uc'), (11, 'zfjfo'), (26, 'rx')
SELECT c, c, c FROM t2 WHERE c || 's' <> 'hqud'
UPDATE t2 SET c = c || 'kb'
SELECT * FROM t2 WHERE (c || 'n' >= 'kbsrs') OR (a >= a)
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 18, 'rdqyk'), (3, 6, -19, 'esi'), (1, 1, -27, 's')
INSERT INTO t3 (k, s) VALUES (2, 'a')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
SELECT * FROM t2
SELECT id + 2 FROM t1
SELECT a, b, n FROM t2 WHERE a = 6
INSERT INTO t3 (k, s) VALUES (12, 'c'), (5, 'rq'), (3, 'edrb')
SELECT * FROM t2 WHERE ((c || 'v' <> 'cbwn') OR (b < 7)) AND (a IS NOT NULL)
SELECT n, c FROM t2 WHERE NOT (NOT (c <> c))
INSERT INTO t1 (id, v, name) VALUES (26, -46, 'iyvu')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-2, 39, 'uxmmq'), (32, -2, NULL)
SELECT b, b % 7, n FROM t2 WHERE ((n >= a) AND (n + 3 = -14)) AND ((n > n) OR (b = n))
INSERT INTO t1 (id, v, name) VALUES (-2, -26, 'r'), (14, 18, 'do')
SELECT * FROM t2 WHERE ((n * 2 <> 12) AND (b % 3 <> -17)) OR ((c <> 'pnj') AND (c = c))
DELETE FROM t1
ROLLBACK
BEGIN
UPDATE t2 SET n = n % 3 WHERE NOT ((a <= n) AND (a >= -26))
SELECT -35, s, k FROM t3
SELECT * FROM t3 WHERE NOT ((k IS NULL) AND (k + 9 <> -16))
INSERT INTO t3 (k) VALUES (12), (9), (6)
INSERT INTO t3 (k, s) VALUES (18, 'xfvhf'), (22, 'tbaw')
DROP TABLE IF EXISTS t1
UPDATE t2 SET n = -27
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -5, 'suh'), (3, 5, 39, 'qeeli')
SELECT id + 4 FROM t1 WHERE name || 'isu' <= 'mi'
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 41, 'nvi')
SELECT * FROM t3 WHERE k > k
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, 'l'), (3, 1, 17, 'plgep')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n + 8, c = c || 'dxzbr' WHERE n = b
INSERT INTO t1 (id, v, name) VALUES (38, 5, 'pglz'), (28, 22, NULL), (21, 28, 'mg')
UPDATE t2 SET c = c || 'sjh'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT s, s FROM t3
SELECT id + 9, name FROM t1 WHERE name >= 'anml'
UPDATE t2 SET n = n % 3, c = 'vety' WHERE ((-43 > -42) OR (c = c)) OR (a > 27)
SELECT name FROM t1 WHERE name >= name
SELECT * FROM t2 WHERE (n IS NULL) OR ((c <= c) AND (b - 5 <= 33))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 46, 'uprzn')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'acyge')
INSERT INTO t3 (k, s) VALUES (13, 'd'), (1, 'xfv'), (0, 'wngd')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 10, 'eiwhv'), (1, 3, 32, 'hb'), (0, 1, -2, 'xbumj')
SELECT * FROM t3
UPDATE t1 SET v = v + 4, name = name || 'he'
DELETE FROM t1
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (14), (9)
UPDATE t2 SET n = -10, c = c || 'ih'
SELECT * FROM t2 WHERE ((c = c) OR (c IS NOT NULL)) OR (NOT (b <= n))
INSERT INTO t3 (k, s) VALUES (29, 'hxz')
UPDATE t3 SET s = 'nhue' WHERE k % 2 >= -19
DELETE FROM t1
INSERT INTO t3 (k) VALUES (12), (7)
UPDATE t2 SET c = c || 'ldtn'
UPDATE t3 SET s = s || 'pug'
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
ROLLBACK
UPDATE t1 SET name = 'arn', v = -28 WHERE id <> -28
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 26, 'ylyxe'), (2, 5, 46, 'q')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 34, 'ncca')
SELECT name FROM t1 WHERE id >= v
UPDATE t2 SET c = NULL, n = n % 2 WHERE (NOT (a + 7 = 7)) AND ((c > c) AND (a >= n))
UPDATE t1 SET name = 'wlir', v = v - 6 WHERE name IS NOT NULL
DELETE FROM t1
COMMIT
BEGIN
UPDATE t2 SET c = c || 'q', n = n - 7 WHERE n IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (9, 23, 'smv'), (27, 40, NULL), (5, NULL, NULL)
UPDATE t2 SET n = -8, c = c || 'pzj' WHERE c <> c
INSERT INTO t3 (k) VALUES (16), (19), (9)
DELETE FROM t2
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, 36, 'pltf'), (21, 14, NULL), (13, NULL, 'ojv')
INSERT INTO t1 (id, v, name) VALUES (9, 24, 'sy'), (4, 40, 'cvvh'), (24, 9, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -3, 'ds'), (0, 3, -5, 'yxhws'), (1, 4, -32, 't')
UPDATE t3 SET s = 'twe'
SELECT k, s, s FROM t3
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (27, 'le'), (13, 'e'), (7, 'dcp')
SELECT name, name, v AS al2 FROM t1 WHERE name IS NULL
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (5, 0, 'nh'), (2, 38, 'qx')
BEGIN
SELECT * FROM t2 WHERE (NOT (a + 1 > 13)) AND ((18 > -40) AND (b IS NOT NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'uo'
UPDATE t1 SET name = NULL, v = v - 6 WHERE NOT ((v - 2 > -8) AND (name || 'oje' >= 'xr'))
INSERT INTO t3 (k) VALUES (23), (8), (27)
DELETE FROM t1 WHERE NOT (NOT (id < 24))
DROP TABLE IF EXISTS t1
INSERT INTO t1 (id, v, name) VALUES (40, 2, 'jyra')
SELECT * FROM t3
INSERT INTO t3 (k) VALUES (12), (24), (30)
INSERT INTO t1 (id, v, name) VALUES (29, 12, 'byj')
UPDATE t1 SET name = name || 'tb' WHERE 'ouo' >= 'v'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
DELETE FROM t3 WHERE k < k
BEGIN
DROP TABLE IF EXISTS t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t1 WHERE -29 = -20
INSERT INTO t3 (k, s) VALUES (3, 'yy'), (0, 'ao'), (2, 'pmffa')
UPDATE t3 SET s = s || 'tvcq'
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 3, 'pfbni')
INSERT INTO t3 (k, s) VALUES (15, 'duues'), (4, 'iq'), (10, NULL)
SELECT v % 7 FROM t1
INSERT INTO t3 (k, s) VALUES (21, 'tkd'), (9, NULL), (6, 'fbad')
INSERT INTO t1 (id, v, name) VALUES (12, -31, 'ssgm'), (32, 15, 'xi')
UPDATE t2 SET c = NULL WHERE b > a
UPDATE t2 SET c = c || 'n' WHERE n + 5 <> -7
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT a FROM t2 WHERE ((c >= c) AND (c >= c)) OR ((c IS NULL) AND (n <= b))
COMMIT
BEGIN
SELECT k FROM t3 WHERE ((s < s) OR (k - 8 = -48)) AND (s <= 'hjibg')
INSERT INTO t1 (id, v, name) VALUES (17, NULL, 'r')
SELECT * FROM t3 WHERE ((k > k) AND (k >= k)) AND (('oin' || s < 'c') AND (k IS NOT NULL))
UPDATE t1 SET name = name || 'r' WHERE NOT ((id <= -31) AND (id < id))
SELECT -47, v, name FROM t1 WHERE (id IS NOT NULL) OR (NOT (name IS NULL))
INSERT INTO t1 (id, v, name) VALUES (36, NULL, 'goed')
DELETE FROM t3
COMMIT
BEGIN
UPDATE t3 SET s = s || 'xn' WHERE s <= s
UPDATE t2 SET c = c || 'colvb', n = n - 8 WHERE (n >= a) OR ((b <> b) OR ('ixox' <> 'h'))
INSERT INTO t3 (k, s) VALUES (25, 'kson'), (16, 'pyb')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'qqly', v = 36
UPDATE t2 SET c = c || 'kzi' WHERE (c IS NOT NULL) AND ((n * 3 >= -37) OR (10 <> 40))
SELECT id, name, id FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k) VALUES (5), (9), (21)
UPDATE t1 SET name = name || 'tawgo' WHERE ((40 < -20) OR ('g' > 'ccb')) AND ((id = -5) OR (id = id))
DELETE FROM t2 WHERE (b > -26) OR (NOT (c || 'bno' >= 'rtfxe'))
SELECT * FROM t1 WHERE NOT ((v > 19) OR (name >= 'jgmjx'))
SELECT -4, k AS al1, k FROM t3 WHERE (s IS NOT NULL) OR ((s > s) AND (k IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (3, 14, 'nbfyi')
INSERT INTO t3 (k) VALUES (20), (15), (4)
INSERT INTO t1 (id, v, name) VALUES (3, 38, 'pythb'), (8, NULL, 'bwxm')
COMMIT
BEGIN
DELETE FROM t2 WHERE c >= c
INSERT INTO t1 (id, v, name) VALUES (39, -18, 'kctww'), (35, NULL, 'okm'), (0, 5, 'sbegk')
INSERT INTO t3 (k, s) VALUES (23, 'igh')
DELETE FROM t2
SELECT k % 7, k / 2, k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 9, 'lxl'), (1, 5, -19, 'gjew')
SELECT k / 2 AS al0, s, k + 6 FROM t3 WHERE k = k
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -39, NULL)
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -9, NULL), (3, 1, 13, NULL)
DROP TABLE IF EXISTS t2
UPDATE t1 SET v = v % 3
DELETE FROM t1 WHERE (NOT (name <= name)) OR (id + 6 <> 29)
UPDATE t3 SET s = 'mcnre' WHERE ((k >= k) AND (k * 2 > -32)) OR ((k = k) AND (k = k))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 5, 'puj'), (3, 2, -18, 'krwzh'), (1, 2, -39, 'ou')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'jya' WHERE NOT (v = -44)
INSERT INTO t1 (id, v, name) VALUES (-1, NULL, NULL)
UPDATE t2 SET c = 'so', n = n % 3 WHERE a > -21
SELECT * FROM t1 WHERE ((name IS NULL) OR (v <> id)) AND ((v > id) OR ('qmc' = 'jfzh'))
SELECT s, s FROM t3 WHERE ('bd' || s >= 'ixsry') OR (k >= 15)
DELETE FROM t1 WHERE NOT ((v > id) AND (name IS NULL))
SELECT * FROM t3 WHERE k <> -45
SELECT v + 3 AS al0 FROM t1
SELECT s, k + 2 FROM t3 WHERE k + 9 < -44
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t2 WHERE (NOT (b - 7 = -10)) OR (NOT (c >= c))
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 31, NULL), (3, 0, 0, NULL), (2, 2, -49, 'sboek')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT a FROM t2
DELETE FROM t3
SELECT * FROM t2
UPDATE t2 SET c = c || 'qx', n = n + 5 WHERE ((c = c) AND ('tdk' > 'nuoms')) OR ((n = a) AND (b = 45))
SELECT * FROM t3 WHERE NOT (NOT (s IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (1, 'cr'), (11, 'yymo'), (28, 'esd')
COMMIT
BEGIN
SELECT k, k + 5 AS al1, k FROM t3 WHERE k + 5 <= -28
UPDATE t2 SET c = NULL WHERE (c < 'sx') OR (NOT ('kz' <= 'vnz'))
SELECT * FROM t3 WHERE k = 45
COMMIT
SELECT s, s, s FROM t3 WHERE k <= k
BEGIN
UPDATE t2 SET n = n % -3, c = c || 'hx'
INSERT INTO t3 (k) VALUES (4), (11), (9)
UPDATE t3 SET s = s || 'xfgg' WHERE NOT (k > 15)
SELECT * FROM t3
UPDATE t3 SET s = 'x'
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -22, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
