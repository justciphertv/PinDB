CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c, n AS al1, c FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t1
DELETE FROM t3 WHERE k IS NOT NULL
DELETE FROM t1 WHERE ('mhdod' || name = 'ucrtv') AND ((name || 'cs' = 'orj') AND (v * 2 <= -37))
DELETE FROM t2 WHERE a + 4 <> -40
INSERT INTO t1 (id, v, name) VALUES (13, NULL, 'vpcfa')
COMMIT
INSERT INTO t3 (k, s) VALUES (28, NULL), (24, 'fgi'), (28, 'xece')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (35, -29, 'veysz')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -9, 'lvsji')
SELECT k FROM t3 WHERE (s || 'efdfo' < 'o') OR ((s < s) OR (k <> -33))
SELECT c, c, b FROM t2 WHERE (NOT (n >= n)) AND (c > c)
SELECT c FROM t2
SELECT k + 8 AS al0 FROM t3 WHERE k + 9 <> -25
DELETE FROM t3
SELECT b - 3 FROM t2 WHERE NOT (n + 3 <> -13)
UPDATE t2 SET n = -31
INSERT INTO t3 (k, s) VALUES (10, 'sm'), (16, 'iqdj')
SELECT k % 2 AS al0 FROM t3
INSERT INTO t3 (k) VALUES (15), (6)
COMMIT
BEGIN
SELECT k, k, s FROM t3
DELETE FROM t2 WHERE NOT (n + 7 = -6)
UPDATE t2 SET c = c || 'lg', n = n - 3 WHERE 'gcmj' || c >= 'koroz'
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'maaqw'), (27, NULL, 'v'), (17, 0, 'bkn')
DELETE FROM t1 WHERE NOT (v IS NOT NULL)
DELETE FROM t3 WHERE ((s IS NOT NULL) OR (k >= -16)) AND ((k > -11) AND (k >= k))
SELECT * FROM t1 WHERE (id IS NULL) AND ((name <> 'o') AND (v > 15))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 10, NULL)
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT k FROM t3 WHERE (NOT (s <= 'mi')) AND ((k < k) AND (s IS NOT NULL))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT -40 AS al0, k - 7 FROM t3
UPDATE t3 SET s = 'qnest' WHERE NOT (40 = 24)
UPDATE t2 SET c = 'ap', n = 4 WHERE c IS NULL
UPDATE t2 SET c = c || 'fej', n = -6 WHERE (NOT ('uwp' || c > 'vzsk')) OR (c IS NULL)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (5, 'rfoh'), (12, 'jnaz')
DELETE FROM t3 WHERE k * 2 > -11
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, NULL, 'kdee'), (4, 0, 26, 'vft'), (6, 0, NULL, 'gj')
DELETE FROM t1
SELECT name FROM t1
SELECT k / 3 AS al0 FROM t3 WHERE (NOT (k > 4)) AND ((k <= k) OR (s = s))
INSERT INTO t3 (k, s) VALUES (11, 'x')
INSERT INTO t1 (id, v, name) VALUES (18, 45, 'u'), (30, -29, 'vxwfd')
UPDATE t1 SET v = 21, name = name || 'hlwf' WHERE id <= v
COMMIT
BEGIN
SELECT v, id FROM t1 WHERE (name > name) AND ((name IS NOT NULL) AND (id <> id))
SELECT v, v FROM t1 WHERE v <> 49
UPDATE t2 SET n = n % 3, c = 'uooh'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 0, 'wi'), (1, 0, -25, 'ton')
INSERT INTO t1 (id, v, name) VALUES (4, 32, 'eu')
INSERT INTO t3 (k, s) VALUES (13, 'avb')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 22, NULL), (3, 5, -6, NULL), (1, 6, NULL, 'leqje')
SELECT a, a FROM t2 WHERE 'ebkl' <> 'lwxt'
INSERT INTO t3 (k) VALUES (22), (12), (13)
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 48, 'wuzg'), (4, 1, -12, 'i')
INSERT INTO t1 (id, v, name) VALUES (19, -46, 'tz'), (3, 14, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n - 3, c = 'yum' WHERE c = c
SELECT * FROM t3 WHERE ('t' > 'p') AND (k >= k)
SELECT c, -40, b - 3 FROM t2 WHERE NOT (c > 'jgil')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 3, 't'), (2, 4, 26, NULL), (3, 5, 43, NULL)
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 'rxdci'), (14, -45, 'oukpu'), (5, 18, 'sf')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, NULL, 'peq'), (6, 0, 11, 'omo')
BEGIN
SELECT name FROM t1
SELECT * FROM t1 WHERE id <> 6
INSERT INTO t3 (k) VALUES (6)
SELECT * FROM t2 WHERE (n IS NULL) AND ((c < c) OR (c > c))
INSERT INTO t1 (id, v, name) VALUES (34, -18, 'a'), (0, 4, 'tdfu')
UPDATE t1 SET name = name || 'o', v = v + 6
INSERT INTO t1 (id, v, name) VALUES (15, 4, 'ep'), (33, 28, 'd'), (8, 20, 'qb')
SELECT name, id FROM t1 WHERE name > name
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT c, c, b / 2 AS al2 FROM t2 WHERE NOT (c >= c)
SELECT name, id, id FROM t1 WHERE id IS NULL
COMMIT
BEGIN
SELECT * FROM t3 WHERE k < -46
INSERT INTO t3 (k, s) VALUES (7, 'euez'), (9, 'rgp'), (8, 'unutm')
DROP TABLE t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, NULL, 'd'), (0, 6, NULL, NULL), (1, 4, 10, 'n')
DELETE FROM t1 WHERE NOT ((v = id) OR (name IS NULL))
SELECT id FROM t1 WHERE name = name
SELECT * FROM t2 WHERE c IS NULL
UPDATE t2 SET n = n - 9
UPDATE t3 SET s = 'sv'
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 48, 'm'), (0, 4, -5, 'lbzgu'), (1, 2, 11, NULL)
INSERT INTO t1 (id, v, name) VALUES (10, -45, 'ln')
COMMIT
BEGIN
DROP TABLE IF EXISTS t2
SELECT * FROM t2
SELECT v + 7 AS al0 FROM t1
SELECT c, a AS al1 FROM t2 WHERE (NOT (c < c)) AND ((n - 4 <= 40) OR (n < -38))
INSERT INTO t1 (id, v, name) VALUES (17, -50, 'v')
INSERT INTO t3 (k, s) VALUES (24, NULL), (9, 'fxon')
SELECT * FROM t1
COMMIT
BEGIN
SELECT b + 7 AS al0, n, a + 5 AS al2 FROM t2
ROLLBACK
BEGIN
SELECT n / -3 AS al0, b FROM t2 WHERE (b - 5 < 25) AND (c = c)
SELECT name FROM t1 WHERE NOT ('ikg' <= 'jno')
UPDATE t2 SET n = n % 3, c = c || 'bzrcn' WHERE (c || 's' <= 'lp') OR ((b % 7 <= -3) AND (n - 5 >= -23))
DELETE FROM t1 WHERE ((name < name) OR (id <> v)) AND (NOT (name <= 'bj'))
SELECT n, n FROM t2 WHERE n <> 29
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 50, 'nu')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -49, 'ap'), (4, 0, -48, NULL)
SELECT v, v, v FROM t1
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (5, 'tpw'), (3, 'pzo')
UPDATE t2 SET c = c || 'gyd'
DROP TABLE IF EXISTS t1
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 49, 'w')
SELECT k + 4 AS al0, s FROM t3 WHERE s || 'i' = 'eeuz'
INSERT INTO t1 (id, v, name) VALUES (4, 24, 'f'), (24, NULL, 'ikjt')
COMMIT
BEGIN
SELECT * FROM t2 WHERE (NOT (b + 5 >= -43)) AND (b > a)
SELECT id FROM t1 WHERE id <> v
SELECT s FROM t3
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
BEGIN
SELECT * FROM t3 WHERE s <= s
INSERT INTO t1 (id, v, name) VALUES (7, 41, 'v'), (39, 37, 'h'), (31, -10, NULL)
SELECT v + 8, v FROM t1 WHERE v - 8 >= 29
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'duy' WHERE s <= 'pgo'
UPDATE t2 SET n = n % 7, c = 'rpvz' WHERE c <> c
SELECT a + 8 FROM t2
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (8, 3, 'x'), (14, -33, NULL), (7, 41, 'mfk')
SELECT * FROM t3 WHERE ((k >= k) OR (k >= 22)) OR (s = s)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v % -3 WHERE v >= 22
UPDATE t3 SET s = s || 'eqja' WHERE ((k < -31) OR (s < s)) OR (NOT (k <= k))
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'bg'), (14, NULL, 'pc'), (31, -19, NULL)
SELECT n + 3 AS al0, n FROM t2 WHERE ((c IS NOT NULL) AND (c <= 'k')) AND (NOT (n = a))
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 43, 'aqhj')
INSERT INTO t1 (id, v, name) VALUES (6, 36, 'nnlia'), (11, -44, 'zxugj'), (-1, 35, 'l')
COMMIT
BEGIN
SELECT * FROM t3 WHERE s >= s
INSERT INTO t3 (k, s) VALUES (8, 'hqb'), (24, NULL), (11, 'rtsnz')
INSERT INTO t3 (k, s) VALUES (16, 'fwg'), (20, 'ufig'), (15, NULL)
SELECT s, k FROM t3 WHERE s IS NULL
SELECT * FROM t3 WHERE -20 > 41
ROLLBACK
BEGIN
SELECT n + 5 AS al0 FROM t2
INSERT INTO t3 (k, s) VALUES (7, 'tgk'), (13, 'b')
UPDATE t3 SET s = s || 'c' WHERE k * 2 = -15
UPDATE t2 SET n = -15 WHERE c <= c
UPDATE t3 SET s = s || 'bms'
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 34, NULL), (2, 0, NULL, 'hij'), (5, 2, 13, 'wbfgw')
SELECT name, id % 2 AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -4, 'hd')
SELECT id AS al0, name, 37 AS al2 FROM t1 WHERE NOT (v IS NULL)
COMMIT
DROP TABLE t2
BEGIN
DELETE FROM t2 WHERE (('bq' > 'k') AND (b <> -31)) AND ((c > c) OR (n - 9 <> 22))
INSERT INTO t3 (k) VALUES (26), (17), (6)
INSERT INTO t1 (id, v, name) VALUES (29, 47, 'brwk'), (40, 21, NULL), (9, 27, 't')
SELECT v AS al0, name, v - 2 FROM t1 WHERE v * 2 <> -38
DELETE FROM t2 WHERE c <= 'xk'
SELECT a % -3 AS al0, a % 2 AS al1 FROM t2
INSERT INTO t3 (k, s) VALUES (29, 'nef')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -44, 'ohtc')
UPDATE t2 SET n = 23 WHERE a = 32
UPDATE t1 SET name = 'nobi'
UPDATE t1 SET name = 'jklzm', v = v - 9 WHERE ((id + 8 < 34) AND (name || 'kia' >= 'dtctm')) OR ((v IS NOT NULL) AND (v IS NOT NULL))
COMMIT
BEGIN
UPDATE t3 SET s = 'xyb'
INSERT INTO t3 (k, s) VALUES (9, 'gq'), (5, 'ihz')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (12, 'm')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -41, 'mc')
SELECT * FROM t2
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
SELECT s, s, k FROM t3
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT b, 13, a FROM t2 WHERE n % 2 = 1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id % 3, name FROM t1
INSERT INTO t1 (id, v, name) VALUES (37, -22, 'jxmv'), (-2, -41, 'btal')
DELETE FROM t3
SELECT k - 7 AS al0 FROM t3 WHERE ((k = k) OR ('mvxaj' || s >= 'sxcwi')) OR (k * 3 < -49)
SELECT * FROM t2 WHERE n = a
DELETE FROM t3 WHERE s IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 6, 'tmld'), (2, 1, 43, 'john'), (3, 6, 42, 'lrqj')
INSERT INTO t1 (id, v, name) VALUES (26, -50, 'p'), (20, NULL, 'qui')
DELETE FROM t2 WHERE NOT ((a < 44) AND (a % 3 >= -49))
SELECT * FROM t1 WHERE (name >= 'n') AND (v - 6 <= -19)
DELETE FROM t3
SELECT * FROM t1 WHERE v <= 34
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -18, 'vvvl')
INSERT INTO t1 (id, v, name) VALUES (33, NULL, 'g'), (3, -46, 'ulw'), (11, -6, 'dgqk')
SELECT * FROM t2 WHERE b >= -48
SELECT * FROM t2 WHERE n - 9 <> -8
SELECT a FROM t2
INSERT INTO t3 (k) VALUES (17), (10), (12)
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -46, 'wvl'), (0, 4, 25, 'lh'), (0, 6, 19, 'g')
SELECT * FROM t3 WHERE k IS NULL
SELECT b FROM t2 WHERE NOT (b IS NOT NULL)
UPDATE t1 SET v = v + 8, name = name || 'nw' WHERE name IS NULL
COMMIT
BEGIN
SELECT c FROM t2 WHERE b = -46
ROLLBACK
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = v % -3 WHERE 'elab' >= 'afw'
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, NULL, 'lnbho')
COMMIT
BEGIN
DELETE FROM t3
DELETE FROM t2 WHERE 'l' || c <> 'cp'
SELECT k + 6, k AS al1, k FROM t3 WHERE s IS NULL
SELECT 24 AS al0, s FROM t3 WHERE ((k IS NULL) AND (k + 7 <> -30)) OR (s IS NOT NULL)
INSERT INTO t3 (k) VALUES (24)
SELECT k % 3 AS al0, k FROM t3 WHERE k >= k
SELECT -46 AS al0, n, n FROM t2 WHERE ((a + 5 = -16) OR (a < b)) OR ((c > c) AND (a = n))
COMMIT
BEGIN
SELECT c FROM t2 WHERE a + 4 > 30
INSERT INTO t1 (id, v, name) VALUES (-4, NULL, 'oi'), (13, NULL, 'd'), (-1, 6, 'etnnj')
DELETE FROM t3 WHERE k <> k
SELECT k - 4 AS al0 FROM t3 WHERE NOT (('vs' || s < 'kxb') OR (s < s))
SELECT v, id, name FROM t1 WHERE NOT (name = name)
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 14, 'aiux')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (6, 19, 'hdm'), (29, -6, 'mnm'), (28, 12, 'luytg')
SELECT id + 5, id AS al1, v AS al2 FROM t1 WHERE (NOT (name <> name)) AND (('weyw' <= 'edt') AND (v + 8 <= 44))
SELECT a, b + 9, a FROM t2 WHERE a % 7 <> 21
UPDATE t2 SET n = n - 4 WHERE (-43 < -50) OR (NOT (c IS NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 8, 'feayf'), (1, 3, NULL, 'vmnr')
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 12, 'xykwq'), (3, 1, 48, 'vro')
INSERT INTO t1 (id, v, name) VALUES (31, 48, NULL), (-4, 32, 'lra'), (18, 40, 'rmzdn')
SELECT s FROM t3 WHERE NOT (k + 3 = 35)
INSERT INTO t3 (k, s) VALUES (23, 'qfu'), (3, 'smdn')
INSERT INTO t3 (k) VALUES (21), (9)
UPDATE t2 SET c = 'e', n = n % 3 WHERE (c IS NULL) OR (NOT (a - 1 < -21))
DELETE FROM t1 WHERE id + 2 < 15
SELECT * FROM t1 WHERE (v % -3 < 8) AND ((v * 2 <= 26) AND (name <= name))
UPDATE t2 SET n = -23, c = 'vskd' WHERE a IS NULL
SELECT c, c, c FROM t2 WHERE n < 35
COMMIT
BEGIN
DROP TABLE t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 16, 'yk')
SELECT s, s, k % 2 AS al2 FROM t3 WHERE NOT (46 > 40)
INSERT INTO t3 (k) VALUES (21), (15)
COMMIT
BEGIN
SELECT a FROM t2
SELECT * FROM t3 WHERE NOT (s >= s)
UPDATE t2 SET c = 'zenyy' WHERE (n * 2 > 29) OR (n = b)
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 27, NULL), (5, 6, NULL, 'jffq')
DELETE FROM t1 WHERE name > 'cp'
UPDATE t3 SET s = s || 'r'
SELECT b AS al0 FROM t2 WHERE a * 2 = -50
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 16, 'ivn')
DELETE FROM t1 WHERE id + 5 > 11
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (33, 25, 'a'), (39, 47, 'wnn')
UPDATE t2 SET n = n + 5, c = 'dcw' WHERE 'r' || c = 'ld'
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (24, 'jrdsz'), (9, NULL), (2, 's')
SELECT id FROM t1 WHERE name IS NOT NULL
SELECT * FROM t1 WHERE name >= name
UPDATE t3 SET s = 'c'
SELECT name FROM t1 WHERE ((id <= -40) OR (name IS NOT NULL)) OR (v % 2 = 10)
UPDATE t2 SET n = n - 3
COMMIT
BEGIN
UPDATE t2 SET c = c || 'bglkr' WHERE b < -7
INSERT INTO t1 (id, v, name) VALUES (7, -25, 'gcp'), (7, -30, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE k <> k
UPDATE t3 SET s = 'crz' WHERE ((k IS NULL) AND (s <= s)) AND (s <= s)
SELECT n FROM t2 WHERE a IS NULL
DELETE FROM t3
UPDATE t2 SET n = 12 WHERE NOT (NOT (n < b))
INSERT INTO t1 (id, v, name) VALUES (17, -14, 'ui'), (21, 22, 'zaj')
INSERT INTO t3 (k, s) VALUES (13, 'nbn'), (8, 'd')
DELETE FROM t3 WHERE NOT ((s > s) OR (17 < -2))
DELETE FROM t3 WHERE NOT ((s <> s) OR (s || 'yr' > 'x'))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2 WHERE c = c
ROLLBACK
BEGIN
SELECT k + 4 FROM t3 WHERE (k > k) AND ((k = k) AND (s <> s))
SELECT b, b FROM t2 WHERE c = c
INSERT INTO t3 (k) VALUES (8), (6), (12)
INSERT INTO t3 (k) VALUES (6), (6)
DROP TABLE IF EXISTS t3
SELECT v, v, id AS al2 FROM t1 WHERE (NOT (id + 8 = -24)) AND (id * 2 <= 26)
SELECT a FROM t2 WHERE (a + 4 <= 36) AND ((c <> c) OR (n >= -49))
SELECT b, b, b FROM t2 WHERE ((c IS NOT NULL) AND (a < a)) OR ('xmcla' > 'uu')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'uf'
UPDATE t3 SET s = s || 'gmf' WHERE s <= s
SELECT id, id, id FROM t1 WHERE (v >= -35) OR (id >= -48)
UPDATE t2 SET n = n - 8 WHERE NOT ((c || 'jdavl' > 'biu') AND (c IS NULL))
UPDATE t2 SET c = 'wogp'
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, 30, 'qc')
SELECT * FROM t3 WHERE k - 8 <> 21
UPDATE t3 SET s = s || 'jrq' WHERE ((k < k) OR (k <= k)) OR ('k' >= 'dck')
SELECT * FROM t2 WHERE ((a <= n) AND (b <= -10)) OR (NOT (a <= 15))
DELETE FROM t3 WHERE (NOT (s > s)) OR (k < 13)
DELETE FROM t3 WHERE NOT ((k + 8 <> -46) OR ('b' || s <= 'dxe'))
SELECT * FROM t2 WHERE c <= c
SELECT s, k, k - 7 AS al2 FROM t3 WHERE k <= 29
UPDATE t1 SET name = name || 'b', v = v - 3 WHERE ((v % -3 = 41) AND ('hycr' <= 'hxq')) AND (30 >= 31)
INSERT INTO t3 (k) VALUES (29), (5)
COMMIT
BEGIN
UPDATE t2 SET c = c || 'tytg' WHERE a <= 20
INSERT INTO t3 (k, s) VALUES (3, NULL), (12, 'mzhkz'), (24, 'h')
DELETE FROM t2 WHERE NOT ((n IS NULL) AND (n < a))
UPDATE t1 SET v = v % 3, name = 'y' WHERE v <= 15
SELECT * FROM t2
COMMIT
DELETE FROM t3 WHERE NOT (s <= 'd')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (26, 'uwpj'), (7, 't'), (19, NULL)
DELETE FROM t2 WHERE c || 'dr' <= 'dm'
SELECT name, id % -3, name FROM t1 WHERE NOT ((id < v) OR (name < name))
INSERT INTO t3 (k, s) VALUES (8, 'yyzxn'), (12, 'e'), (16, 'vb')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t2 WHERE c IS NOT NULL
UPDATE t2 SET n = n - 6, c = NULL WHERE NOT ((c > c) OR (b >= n))
SELECT -1 FROM t3 WHERE (NOT (k >= -30)) OR (s < s)
UPDATE t1 SET v = 5, name = NULL WHERE ((id % 3 < 34) OR (name > name)) AND (v > 11)
DELETE FROM t3
COMMIT
BEGIN
DELETE FROM t2 WHERE ((a IS NULL) AND (n IS NOT NULL)) OR ((b IS NOT NULL) AND (15 > 49))
SELECT id FROM t1
UPDATE t1 SET v = v - 4
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 14, NULL)
DROP TABLE IF EXISTS t1
COMMIT
BEGIN
SELECT s, s, k + 9 AS al2 FROM t3
SELECT * FROM t1 WHERE (v * 3 <> 26) AND ((id IS NULL) OR (name IS NULL))
SELECT b FROM t2
SELECT n AS al0 FROM t2
SELECT b FROM t2
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (3, 'zc'), (14, NULL), (10, 'va')
SELECT 49, name FROM t1 WHERE (name || 'w' > 'muyk') AND (v >= id)
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -27, 'exjqv'), (5, 1, -37, 'asemy'), (2, 1, 23, 'bxdl')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1
SELECT v + 2, v, v FROM t1 WHERE NOT ((v = 28) AND (name <= name))
SELECT * FROM t3 WHERE k <> -14
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 24, 'd'), (5, 5, 35, 'tqmo'), (2, 1, -42, 'zm')
SELECT s, k AS al1, k AS al2 FROM t3 WHERE k % 3 <= -46
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 8, 'y')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -27, 'ht'), (2, 5, 40, 'kgfug')
DELETE FROM t2
UPDATE t1 SET v = -43, name = name || 'ucxzg'
SELECT id AS al0, id - 2 AS al1 FROM t1
UPDATE t1 SET v = v + 9, name = name || 'z' WHERE name IS NULL
COMMIT
BEGIN
DELETE FROM t2 WHERE b = -31
INSERT INTO t3 (k) VALUES (22), (9)
INSERT INTO t3 (k) VALUES (17), (1), (9)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 5, 'mgsvu'), (3, 6, -9, NULL)
DELETE FROM t1 WHERE ((id >= 30) OR (v - 8 = 17)) AND (id IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 26, 'vn')
DROP TABLE t2
INSERT INTO t1 (id, v, name) VALUES (-1, -41, NULL), (28, 19, 'pdhtv'), (6, 22, 'axb')
DELETE FROM t1 WHERE name <= name
ROLLBACK
BEGIN
DELETE FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t1 WHERE name IS NOT NULL
UPDATE t1 SET name = name || 'vgkdp' WHERE (NOT (name >= name)) AND ((id % 7 >= 40) AND (id < id))
INSERT INTO t1 (id, v, name) VALUES (7, -20, 'hqj')
COMMIT
BEGIN
UPDATE t1 SET v = 13 WHERE NOT (v = -12)
SELECT k + 8 FROM t3 WHERE (NOT (k <> k)) OR (k - 7 > 25)
SELECT v AS al0, name, v FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (13, 'ztiix'), (11, NULL)
UPDATE t1 SET name = name || 'brgkh', v = v - 1
SELECT -20, k + 3 AS al1, s FROM t3 WHERE (('pfxr' >= 'mmood') AND (s < s)) OR ((k < k) AND (s IS NOT NULL))
INSERT INTO t3 (k) VALUES (26), (27)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = 'u', n = n - 7
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 2, 'd'), (2, 0, 45, 'c')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 33, 'miycj'), (5, 6, -28, 'nmf'), (3, 0, 19, 'h')
SELECT 35, c, a / 7 AS al2 FROM t2 WHERE ((c >= 'v') OR (c || 'vtdv' <= 'xmga')) OR (('fpt' || c <> 'nav') AND (n IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -37, 'yn')
UPDATE t1 SET name = name || 'xg', v = 0 WHERE v <= id
DROP TABLE t3
SELECT s FROM t3
COMMIT
SELECT * FROM t2 WHERE c || 'cd' = 'cttih'
BEGIN
SELECT * FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t3 SET s = s || 'rr'
INSERT INTO t1 (id, v, name) VALUES (29, -28, 'ame'), (32, 33, 'r'), (15, -25, NULL)
SELECT id FROM t1 WHERE ((id <= id) OR (v < -49)) AND (NOT (id IS NULL))
DELETE FROM t3 WHERE NOT (('agzw' || s <= 'm') OR (s >= s))
UPDATE t1 SET name = 'jhmj', v = v - 6
UPDATE t1 SET name = name || 'st' WHERE v >= -50
COMMIT
BEGIN
UPDATE t2 SET n = n % 2 WHERE (a IS NOT NULL) AND ((n IS NOT NULL) OR (n + 6 > -21))
INSERT INTO t1 (id, v, name) VALUES (30, -34, NULL), (19, -36, 'yrcdg'), (0, 46, 'wp')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -2, NULL)
UPDATE t2 SET c = 'tlqi', n = n - 4 WHERE NOT (a IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (20, 'l')
DROP TABLE IF EXISTS t2
SELECT id AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (3, 41, 'jske'), (14, 47, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 46, 'zpj'), (5, 2, 27, NULL), (2, 1, -5, 'yynz')
SELECT name, id + 8 AS al1, name FROM t1 WHERE name = name
UPDATE t2 SET c = 'lxvu', n = n % 7 WHERE (c IS NULL) AND (a >= n)
DELETE FROM t2
SELECT -9 AS al0, k % -3 AS al1, k - 3 FROM t3 WHERE NOT (s <> s)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE NOT (('n' || name <> 'owk') OR ('rz' || name = 'ln'))
SELECT id, name FROM t1 WHERE name || 'dsqo' <> 'iqjl'
INSERT INTO t1 (id, v, name) VALUES (18, NULL, NULL), (31, NULL, 'c'), (36, NULL, 'dj')
INSERT INTO t1 (id, v, name) VALUES (7, NULL, NULL), (23, -43, 'es')
UPDATE t2 SET n = n % 7
COMMIT
BEGIN
SELECT s, s, s FROM t3 WHERE (NOT (k IS NOT NULL)) AND ((k % 3 <= -48) AND (s IS NULL))
SELECT * FROM t3 WHERE s >= s
INSERT INTO t1 (id, v, name) VALUES (31, 37, 'qhpk')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (15, NULL), (20, 'ylld'), (17, 'fhy')
INSERT INTO t1 (id, v, name) VALUES (13, -35, 'pkvf')
INSERT INTO t3 (k, s) VALUES (24, 'hcmhw')
INSERT INTO t3 (k, s) VALUES (2, 'oh'), (4, 'q'), (16, 'ym')
DELETE FROM t2
SELECT a AS al0, n, b FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'ajhn')
SELECT n % -3 AS al0, c, a FROM t2 WHERE (n = n) OR (b <= -29)
INSERT INTO t1 (id, v, name) VALUES (36, -1, NULL)
INSERT INTO t1 (id, v, name) VALUES (6, 14, 'fgcc'), (-4, -33, 'cm'), (0, 34, 'sboql')
SELECT v, id - 6, name FROM t1 WHERE ((name < name) OR (id + 6 >= -42)) OR ((id >= 41) OR (name <> 'gaczx'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, NULL, 'fj'), (1, 4, -18, 'uhjvc'), (6, 5, 0, 'attdi')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT name FROM t1 WHERE v < 34
INSERT INTO t3 (k) VALUES (2), (18)
DELETE FROM t1 WHERE (v IS NULL) AND ((v <= id) OR (v = id))
UPDATE t2 SET c = c || 'ves', n = n % 7
SELECT * FROM t3 WHERE NOT (NOT (k >= k))
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -11, 'ibmx'), (4, 4, -32, 'bb'), (6, 0, 44, 's')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (4, 'df')
COMMIT
DELETE FROM t2 WHERE NOT (b IS NOT NULL)
UPDATE t1 SET v = 41, name = name || 'fyigs' WHERE ((id = v) AND (name IS NOT NULL)) AND (id <> -10)
UPDATE t1 SET v = v % 2, name = name || 'hnzv' WHERE name IS NULL
INSERT INTO t3 (k) VALUES (22), (8)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 1, 'or'), (4, 4, 38, 'mqcxi'), (1, 0, NULL, 'ih')
SELECT b, 15 AS al1, a % 2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (26, NULL, 'mywt'), (39, 0, 'zub')
SELECT name, v, name FROM t1 WHERE v > -30
SELECT id + 6 AS al0 FROM t1 WHERE v + 1 < -16
INSERT INTO t1 (id, v, name) VALUES (-2, -43, 'mfn'), (5, -21, 'kpn')
INSERT INTO t3 (k) VALUES (19), (2)
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'lbmu'), (1, 2, -42, 'jgu'), (6, 4, 13, 'qwmme')
DELETE FROM t2 WHERE n * 3 < 16
INSERT INTO t1 (id, v, name) VALUES (24, -28, 'wv')
DELETE FROM t1
COMMIT
BEGIN
SELECT b, n, c FROM t2 WHERE n * 2 <> 31
UPDATE t2 SET c = c || 'b' WHERE NOT ((c <> 'b') AND (a IS NULL))
COMMIT
DELETE FROM t1 WHERE NOT (NOT (name > 'w'))
UPDATE t2 SET c = 'iqh', n = n % 7 WHERE 'oyb' || c <= 'o'
INSERT INTO t1 (id, v, name) VALUES (-1, -40, NULL), (0, 39, NULL)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 22, NULL), (3, 6, -18, 'a'), (1, 0, 20, NULL)
SELECT v / 3 AS al0, name FROM t1 WHERE (('ymq' < 'wisln') OR ('q' || name <= 'i')) OR ((v < -50) AND (name IS NOT NULL))
UPDATE t2 SET c = 'nmils', n = n + 1 WHERE NOT ((c = c) OR (a >= n))
SELECT v - 8 AS al0, id - 1 AS al1, id AS al2 FROM t1 WHERE 'ef' || name <= 'jlq'
INSERT INTO t3 (k) VALUES (4)
UPDATE t1 SET name = 'xsi'
INSERT INTO t1 (id, v, name) VALUES (15, 38, 'ts'), (24, 27, 'aecxc')
INSERT INTO t3 (k) VALUES (12)
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -26, 'zqw'), (0, 1, -7, 'gvu'), (4, 3, -47, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (21, -37, 'mdt'), (20, 22, NULL), (30, 35, 'onjs')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'fbava')
UPDATE t2 SET n = n % 3, c = c || 'yle'
DELETE FROM t1
SELECT v % 3 AS al0 FROM t1
UPDATE t3 SET s = 'jskxz' WHERE NOT (NOT (12 < 22))
DELETE FROM t2 WHERE (('kjeal' || c <= 'vfe') AND (a < 33)) OR (c >= c)
INSERT INTO t3 (k, s) VALUES (17, 'hratb'), (3, 'wza'), (30, 'wx')
INSERT INTO t1 (id, v, name) VALUES (19, NULL, 'ibpmb'), (33, NULL, 'xfof')
DELETE FROM t2 WHERE (NOT (b IS NOT NULL)) AND (n > n)
UPDATE t3 SET s = 'wpzcd' WHERE s > s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'g' WHERE (s >= s) AND (k IS NOT NULL)
SELECT 34, id / 7, v FROM t1
SELECT v + 5 AS al0, id FROM t1 WHERE ((name <> name) AND (v % 3 > 49)) AND (NOT (v <> id))
INSERT INTO t3 (k, s) VALUES (19, 'fyrel'), (20, 'pqxu')
SELECT -10, a + 3 AS al1, n / 3 AS al2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (12, -11, 'ylcl'), (28, 47, NULL), (2, -8, 'dyq')
DELETE FROM t1 WHERE id - 2 = -7
UPDATE t3 SET s = s || 'k'
SELECT * FROM t1 WHERE 'st' < 'zgp'
SELECT 0 AS al0 FROM t3 WHERE k >= k
SELECT n + 5 AS al0, -43 FROM t2 WHERE n < -1
DELETE FROM t2 WHERE 'hgpbv' < 'zjg'
ROLLBACK
INSERT INTO t3 (k) VALUES (14)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, -14, 'py'), (0, -35, 'pv'), (-3, NULL, 'wm')
UPDATE t1 SET name = 'etz'
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, 39, 'saahx'), (33, -14, 'cav'), (7, 4, 'xhjm')
INSERT INTO t1 (id, v, name) VALUES (3, 25, 'n'), (25, 47, 'bdw'), (33, -16, 'lw')
DELETE FROM t2
DELETE FROM t1 WHERE id < v
INSERT INTO t3 (k, s) VALUES (19, 'v'), (3, NULL), (18, 'brlls')
SELECT s FROM t3 WHERE s < 'gkxc'
DELETE FROM t3 WHERE (k = -15) OR (s IS NOT NULL)
UPDATE t3 SET s = s || 'eq' WHERE k IS NOT NULL
DELETE FROM t2
COMMIT
DELETE FROM t1 WHERE (name > name) AND (id > 28)
BEGIN
UPDATE t1 SET name = NULL
UPDATE t1 SET v = -16 WHERE v * 2 <> -31
SELECT s, k FROM t3
UPDATE t1 SET name = 'up', v = v + 5
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 36, NULL)
UPDATE t1 SET v = v + 8 WHERE NOT (NOT (name <= name))
INSERT INTO t3 (k, s) VALUES (13, 'vsh'), (22, 'ewa'), (0, 'nxp')
SELECT n, c FROM t2 WHERE (c IS NOT NULL) AND (n + 9 <> 37)
INSERT INTO t1 (id, v, name) VALUES (27, -2, 'whmp'), (8, -43, 'pk'), (32, -16, NULL)
UPDATE t3 SET s = s || 'avsk' WHERE NOT (k > k)
COMMIT
BEGIN
UPDATE t3 SET s = s || 'xstx'
UPDATE t1 SET v = 25 WHERE v IS NOT NULL
INSERT INTO t3 (k) VALUES (26), (5)
DELETE FROM t3 WHERE s <= 'utsk'
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -11, NULL)
INSERT INTO t3 (k, s) VALUES (7, 'bks')
SELECT * FROM t3 WHERE (-30 >= 32) AND ((s || 'c' > 'vbcs') OR (s < s))
COMMIT
BEGIN
SELECT name FROM t1 WHERE NOT (NOT (name < name))
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -10, 'sgg'), (2, 6, 4, NULL)
UPDATE t2 SET c = c || 'da', n = n % -3
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -23, 'rh'), (0, 1, -39, 'k'), (0, 3, -14, NULL)
INSERT INTO t3 (k, s) VALUES (9, 'vlfqf')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t3 SET s = s || 'g' WHERE 'iwn' >= 'vnqt'
INSERT INTO t3 (k, s) VALUES (18, 'l'), (5, 'hf')
COMMIT
UPDATE t3 SET s = s || 'u' WHERE NOT (k > -3)
BEGIN
DELETE FROM t2 WHERE c <> c
INSERT INTO t3 (k, s) VALUES (10, NULL), (26, 'xcbr')
INSERT INTO t3 (k, s) VALUES (24, 'ar'), (0, 'n')
SELECT a, a FROM t2 WHERE b - 2 > 4
UPDATE t1 SET name = 'duce' WHERE -28 < -17
SELECT c, n, n AS al2 FROM t2 WHERE c <= c
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, 'qo'), (6, 3, 32, 'wt'), (1, 5, 5, 'ucos')
COMMIT
BEGIN
DELETE FROM t3
UPDATE t3 SET s = 'k' WHERE k * 2 <= -1
SELECT k, k FROM t3 WHERE s >= s
UPDATE t2 SET n = 7, c = c || 'djao' WHERE (c IS NULL) OR (b * 2 >= 29)
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 31, 'mgu'), (5, 6, NULL, NULL), (2, 4, 12, 'vw')
UPDATE t1 SET name = name || 'cz', v = 47 WHERE ((name = name) AND (id > -19)) OR ((name IS NOT NULL) AND (v = v))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 35, 'znv')
SELECT id AS al0, name FROM t1 WHERE v IS NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 13, NULL), (0, 1, 42, NULL), (0, 5, -43, 'rg')
SELECT v AS al0 FROM t1 WHERE NOT ((v <> -27) OR (v = -12))
SELECT id AS al0, id, name FROM t1 WHERE NOT (NOT (id + 1 <> 19))
INSERT INTO t3 (k, s) VALUES (16, 'gkj')
UPDATE t2 SET n = n % 3, c = 'aoznd' WHERE ((a IS NULL) AND (c <> c)) AND ((n + 1 <> -13) AND (c = c))
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = -7 WHERE NOT ((id <= v) AND (name <= name))
DELETE FROM t3 WHERE (NOT (-36 > 4)) AND (NOT (k <> k))
SELECT b AS al0, n + 7 AS al1, n FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT id, name FROM t1 WHERE ((id IS NULL) OR (name IS NULL)) AND (v + 2 <= 29)
UPDATE t2 SET n = n - 4, c = c || 'tcgxv'
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 19, NULL), (2, 2, 47, 'sre')
INSERT INTO t3 (k, s) VALUES (7, 'ucowt'), (28, 'xux')
ROLLBACK
SELECT k, k AS al1 FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT n AS al0, c FROM t2
INSERT INTO t3 (k, s) VALUES (20, 'mwvg'), (21, 'tbe'), (30, 'bpv')
DELETE FROM t1 WHERE ((id IS NOT NULL) AND (id > 18)) OR (id <= 1)
COMMIT
DELETE FROM t1 WHERE (name || 'kbg' <= 'xi') AND (('pa' || name > 'jeof') OR (name <> name))
BEGIN
SELECT b, 38 FROM t2
COMMIT
SELECT v AS al0, id + 8 AS al1, id FROM t1 WHERE id IS NOT NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2
SELECT v, v AS al1, name FROM t1 WHERE ((id IS NOT NULL) OR (v >= 5)) AND ((id + 3 > 43) OR (id IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -5, 'ssp'), (4, 3, 40, 'ivq')
SELECT * FROM t3 WHERE NOT ((35 < -27) AND (k IS NULL))
SELECT c FROM t2 WHERE c IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (1, 22, 'kqkfy')
COMMIT
UPDATE t2 SET n = n % 2, c = 'x' WHERE NOT (c >= 'b')
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 16, 'vtu')
DROP TABLE IF EXISTS t1
COMMIT
BEGIN
SELECT * FROM t3 WHERE ((k > k) OR (s >= s)) AND ('e' || s >= 'b')
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 6, 'yjvp'), (2, 6, -30, 'opnaw'), (2, 1, -37, 'nvi')
SELECT k AS al0, 23 AS al1, k % 2 FROM t3 WHERE NOT ((k < 26) OR (k > k))
INSERT INTO t3 (k, s) VALUES (13, 'z')
UPDATE t1 SET name = NULL, v = -28 WHERE 'zg' < 'qe'
UPDATE t2 SET c = c || 'zcf' WHERE (b <= -33) OR (NOT (c <> c))
INSERT INTO t1 (id, v, name) VALUES (9, -6, 'zpchf')
COMMIT
BEGIN
SELECT * FROM t1 WHERE (name >= name) OR ((name <= 'n') AND (id IS NULL))
SELECT v FROM t1
UPDATE t1 SET v = 26
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
SELECT * FROM t2 WHERE a IS NULL
INSERT INTO t3 (k, s) VALUES (13, 'wfr'), (25, 'suy')
DELETE FROM t3
UPDATE t1 SET name = name || 'phhb', v = v % 3 WHERE ((v + 5 < 29) OR (name IS NULL)) OR ((name >= name) AND ('xht' || name <= 'ibzal'))
SELECT id, v FROM t1 WHERE (id > id) AND (v <> 22)
UPDATE t3 SET s = s || 'hy'
DELETE FROM t2 WHERE a % 7 >= 12
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, NULL, 'x'), (2, 5, -27, 'wjfx')
UPDATE t3 SET s = s || 'xfij' WHERE k >= k
SELECT s FROM t3 WHERE NOT ((s <= 'xg') AND (k <> 12))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 20, 'm'), (4, 6, -16, 'fbpjl')
INSERT INTO t3 (k, s) VALUES (2, 'da'), (17, 'zlro')
UPDATE t1 SET name = 'jl'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3
COMMIT
SELECT * FROM t3
BEGIN
INSERT INTO t3 (k, s) VALUES (1, NULL), (27, NULL)
INSERT INTO t3 (k) VALUES (10), (15), (1)
INSERT INTO t3 (k) VALUES (30), (7)
DELETE FROM t2 WHERE c IS NOT NULL
DELETE FROM t2
COMMIT
BEGIN
DELETE FROM t1 WHERE v IS NOT NULL
COMMIT
BEGIN
SELECT b, c FROM t2
COMMIT
BEGIN
UPDATE t2 SET n = n % -3, c = c || 'iionn'
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'ti'), (0, 5, -48, NULL)
UPDATE t1 SET name = 'msehr' WHERE id IS NULL
INSERT INTO t1 (id, v, name) VALUES (-3, 1, NULL), (33, -24, 'spd'), (37, 6, 'bsub')
COMMIT
SELECT id FROM t1 WHERE ((id * 3 <> -45) OR (name IS NOT NULL)) OR ((v + 2 <> 42) OR (id = 25))
SELECT name FROM t1 WHERE id - 5 > -45
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = NULL WHERE (NOT ('gy' = 'tfncv')) OR ((n - 6 >= -24) AND (a * 3 < 3))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -30, 'equxx')
UPDATE t2 SET c = c || 'zfte', n = 31 WHERE ((b <> -40) OR (c < 'rea')) AND (c >= 'taeiq')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -2, 'ylh'), (6, 5, 14, 'zlh'), (6, 3, 20, NULL)
DELETE FROM t2 WHERE n % 2 >= -44
DELETE FROM t3 WHERE ((k >= -10) OR (k = k)) AND (k + 3 > 13)
UPDATE t1 SET v = v + 1, name = 'o' WHERE v * 2 <> -24
UPDATE t1 SET v = v % 2 WHERE id + 2 >= -45
SELECT s, s FROM t3 WHERE NOT ((s = s) AND (s IS NOT NULL))
SELECT k, k, s FROM t3
COMMIT
UPDATE t1 SET name = name || 'm', v = 13 WHERE (v - 9 <> 5) AND (name >= name)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 34, NULL), (1, 4, 31, 'ezh')
INSERT INTO t3 (k, s) VALUES (6, 'atn'), (19, 'pcu'), (23, 'htz')
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -45, 'nrsn')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t2 WHERE ((n >= 16) AND (b * 2 > -34)) OR ((a < -17) OR ('a' > 'ur'))
SELECT * FROM t1
SELECT k / 2 AS al0, k - 8, k FROM t3 WHERE s > s
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t3 (k, s) VALUES (28, 'ib')
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 17, 'h')
BEGIN
INSERT INTO t3 (k) VALUES (9)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT name FROM t1 WHERE NOT ((id - 8 > -40) OR (v >= 18))
UPDATE t3 SET s = s || 'qn' WHERE k = k
SELECT c, a / 3 FROM t2 WHERE (('ckvda' || c <> 'bp') OR (c = c)) AND (NOT (b - 7 < -24))
SELECT k, k, k AS al2 FROM t3 WHERE k + 3 > 1
DELETE FROM t3
DELETE FROM t1 WHERE NOT (NOT (v IS NULL))
COMMIT
UPDATE t1 SET name = 'edkzm' WHERE name > name
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -50, 'te'), (6, 1, -21, 'ysmf'), (5, 5, -32, 'je')
COMMIT
INSERT INTO t3 (k, s) VALUES (22, 'dqmr'), (3, 'ukd')
BEGIN
SELECT k / 3, s FROM t3
SELECT k - 4, k FROM t3 WHERE (NOT (s >= s)) AND (k + 3 >= -24)
DELETE FROM t2 WHERE (('hpr' = 'jbnp') AND (c <= c)) OR (b < -39)
SELECT * FROM t2 WHERE b = -1
SELECT name FROM t1 WHERE (NOT (id + 1 < 27)) OR ('iwixf' <= 'jg')
ROLLBACK
UPDATE t1 SET v = v + 1, name = 'fkif' WHERE 'pqve' >= 'ptmq'
BEGIN
SELECT * FROM t2 WHERE NOT ((a + 5 < -47) OR (a + 8 <> -14))
UPDATE t1 SET v = v - 9, name = 'hoh' WHERE ((id <= id) OR (v % 7 > 38)) OR ((name IS NOT NULL) AND (name <> name))
INSERT INTO t3 (k, s) VALUES (2, 'q'), (20, 'h')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (40, NULL, 'jzbxi'), (21, NULL, 'jqy'), (-1, -19, 'e')
SELECT name, id - 4, id / 3 AS al2 FROM t1
UPDATE t1 SET name = name || 'scb' WHERE ((id <= v) AND (name <> name)) AND (v >= id)
COMMIT
BEGIN
DELETE FROM t3 WHERE s IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE n > -27
INSERT INTO t1 (id, v, name) VALUES (5, -5, 'duawt'), (34, -15, 'wyyw'), (19, 40, 'tx')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -20, 'pwua')
UPDATE t1 SET v = v + 5, name = 'dqa' WHERE name > 'n'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (24, -45, 'flwn'), (14, 1, 'dili')
UPDATE t3 SET s = s || 'sfrg' WHERE NOT (k <> k)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -18, 'ywg')
SELECT * FROM t1 WHERE NOT (v IS NULL)
COMMIT
UPDATE t2 SET n = n + 1 WHERE NOT (NOT (c > c))
UPDATE t2 SET c = 'g' WHERE (a = -14) OR (-12 >= -45)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 20, 'vm'), (2, 5, -10, 'njmn')
INSERT INTO t3 (k) VALUES (21)
SELECT * FROM t2 WHERE (NOT (c IS NULL)) AND (c IS NULL)
SELECT k FROM t3 WHERE NOT (k + 3 < -9)
INSERT INTO t3 (k, s) VALUES (26, 'upv'), (11, 'b')
DELETE FROM t3 WHERE ((k % 2 < -49) OR (k >= 37)) OR (s <= s)
UPDATE t1 SET v = v - 7 WHERE v < id
SELECT s, k FROM t3 WHERE ((k + 6 <> -10) OR ('ttc' = 'pzmfo')) OR (NOT (k IS NOT NULL))
DROP TABLE IF EXISTS t3
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -18, 'guxk'), (3, 4, -16, 'ga'), (6, 5, -14, NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT v FROM t1 WHERE ((name IS NOT NULL) AND (name < name)) OR (NOT (v <= id))
SELECT id FROM t1
COMMIT
BEGIN
UPDATE t1 SET v = v % -3 WHERE id IS NOT NULL
DELETE FROM t3 WHERE ((s = 'numle') AND (s >= s)) AND ((s = 'et') AND (k % 7 <= -50))
DELETE FROM t2 WHERE a <> 43
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -10, 'agm')
UPDATE t1 SET v = v - 4, name = name || 'u' WHERE NOT (v - 7 < 7)
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 9, 'jwbt'), (0, 5, 41, 'duv'), (0, 1, 2, 'ecjzm')
INSERT INTO t1 (id, v, name) VALUES (7, -45, 'eetml'), (23, 44, 'conju'), (14, 24, 'pglu')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -18, 'cmjbp')
SELECT name, id, v FROM t1 WHERE v IS NOT NULL
COMMIT
BEGIN
DELETE FROM t3 WHERE k % -3 <> -25
UPDATE t3 SET s = s || 'o' WHERE k * 2 <= -31
INSERT INTO t3 (k) VALUES (1), (24)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'wpnl'
COMMIT
UPDATE t1 SET name = name || 'znzjm', v = v + 6 WHERE NOT ((v <> id) OR (v <> v))
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, NULL, NULL), (3, 4, -17, 'bi'), (1, 6, 6, NULL)
UPDATE t2 SET n = n + 7, c = 'xiqh' WHERE (n - 9 < 21) OR ((n IS NOT NULL) OR (b * 3 >= -34))
BEGIN
UPDATE t3 SET s = s || 'h' WHERE (k - 5 >= 37) AND (NOT (s || 'zcraq' < 'j'))
SELECT n, b FROM t2 WHERE (('hfz' >= 'gox') OR (c = c)) OR ((34 <> 39) AND (b IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'hpryl')
SELECT k + 2 FROM t3
SELECT * FROM t1 WHERE v % 7 >= 48
SELECT a % 2 FROM t2 WHERE (c < c) AND ((a + 5 >= -40) OR (b > -22))
INSERT INTO t1 (id, v, name) VALUES (21, NULL, 'vkpsp'), (3, -15, 'vdkrn'), (9, -29, 'mdmg')
UPDATE t1 SET v = 45, name = NULL
SELECT s, s FROM t3 WHERE k + 1 = -42
SELECT n, n, a AS al2 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 1, NULL)
COMMIT
UPDATE t1 SET v = v % 3 WHERE id IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE a >= -37
SELECT k + 6 FROM t3 WHERE ((k + 6 < -17) OR (k < -6)) OR ((k > -21) OR (k <> k))
SELECT k / 7, k % 2 AS al1, k - 5 AS al2 FROM t3
DELETE FROM t2
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -28, 'f')
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -43, 'ovrs'), (1, 1, 40, 'ic'), (6, 2, 28, 'tkujl')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 13, 'twips'), (6, 0, NULL, 'm')
INSERT INTO t3 (k, s) VALUES (1, NULL), (6, 'jgr'), (10, 'hkmks')
INSERT INTO t3 (k) VALUES (3), (30), (22)
UPDATE t2 SET c = 'yw', n = n + 6 WHERE NOT (b - 3 < -10)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (27, 'thb'), (15, 'p'), (25, 'ow')
INSERT INTO t1 (id, v, name) VALUES (-5, -11, 'hnl'), (0, 35, 'cof')
INSERT INTO t1 (id, v, name) VALUES (32, NULL, NULL), (19, 46, 'jrgp')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -2, NULL), (2, 2, 6, 'g')
UPDATE t3 SET s = 'xwaes' WHERE ((k * 3 = -36) OR (s <> s)) OR ((k + 3 > -30) AND (k IS NULL))
UPDATE t1 SET name = name || 'eipuw' WHERE (v IS NULL) OR ((id = v) OR (id <> id))
UPDATE t3 SET s = 'ronej' WHERE ((k > k) OR (k <= 28)) OR (NOT (k IS NOT NULL))
INSERT INTO t3 (k) VALUES (6), (27), (23)
ROLLBACK
UPDATE t2 SET c = 'ejgle', n = -29 WHERE c <> c
BEGIN
UPDATE t2 SET n = n - 4, c = c || 'ba' WHERE a % -3 > 42
UPDATE t2 SET c = 'qvx', n = n - 6
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (17, 'o'), (5, 'gdjx')
DELETE FROM t3 WHERE (('ir' > 'mam') OR (s IS NULL)) OR ((k IS NULL) AND (k IS NOT NULL))
SELECT k, k / 2 AS al1 FROM t3
SELECT s, k, k FROM t3
INSERT INTO t3 (k) VALUES (3), (1)
SELECT * FROM t3 WHERE (k IS NOT NULL) AND ((s >= s) OR (s IS NULL))
SELECT * FROM t2
COMMIT
SELECT k + 2 AS al0, -5 AS al1 FROM t3 WHERE k <= k
BEGIN
SELECT 37 AS al0 FROM t2 WHERE NOT (c <= c)
DELETE FROM t1 WHERE ((v IS NOT NULL) OR ('e' || name > 'ugcm')) OR (id * 2 = 45)
UPDATE t1 SET name = name || 'yvnjw'
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 25, 'fvhk')
SELECT k FROM t3 WHERE ((s = s) OR (s <= s)) OR ((k > -15) AND (s <> 'jn'))
DROP TABLE IF EXISTS t3
SELECT k AS al0, k FROM t3 WHERE k <> -42
SELECT * FROM t1 WHERE NOT (name = name)
INSERT INTO t3 (k, s) VALUES (10, 'im'), (13, 'ih'), (6, 'xpfx')
INSERT INTO t3 (k, s) VALUES (5, NULL)
UPDATE t1 SET name = 'aouq' WHERE NOT ((v >= id) AND (id < id))
UPDATE t3 SET s = s || 'hx' WHERE NOT (NOT (s || 'qmmap' > 'zhxj'))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (12, 'f'), (14, NULL)
SELECT k, k FROM t3 WHERE k = -31
INSERT INTO t1 (id, v, name) VALUES (5, 9, 'bfptd'), (12, 28, NULL)
ROLLBACK
BEGIN
SELECT k - 6 AS al0 FROM t3
SELECT * FROM t1 WHERE v IS NOT NULL
UPDATE t2 SET n = n % 2, c = 'nwphu' WHERE ((a IS NOT NULL) AND (n < -40)) OR ((b - 7 <> 22) OR (c IS NULL))
UPDATE t3 SET s = s || 'ft' WHERE k > 1
INSERT INTO t1 (id, v, name) VALUES (10, -6, 'r'), (5, 47, 'telvo')
SELECT c, c, c FROM t2
SELECT id - 5 AS al0 FROM t1
UPDATE t2 SET n = 7, c = c || 'rtfg' WHERE a >= -27
SELECT * FROM t2 WHERE ((b + 8 <= 13) AND (c = c)) AND ((a < n) OR (a * 2 = 37))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b, b + 1 AS al1, 23 AS al2 FROM t2
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (2, 43, 'gsht'), (40, 26, 'hr')
DELETE FROM t1 WHERE NOT (v <= 5)
COMMIT
UPDATE t2 SET c = c || 'pwsz'
SELECT -20 AS al0, k, s FROM t3 WHERE (k <> -11) AND ((35 = 23) AND (-23 >= -27))
DELETE FROM t1 WHERE (id < -47) AND (id = 50)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'osva' WHERE NOT (k IS NOT NULL)
SELECT v FROM t1 WHERE NOT (NOT (v IS NULL))
UPDATE t1 SET v = v - 4, name = 'bjyrs' WHERE (id > id) AND (-17 <= -21)
SELECT s, k + 1 AS al1, k AS al2 FROM t3 WHERE NOT (k - 5 < -7)
INSERT INTO t3 (k, s) VALUES (4, 'ne'), (13, 'dt'), (18, 'jcdn')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (29, -31, 'esdg'), (24, 12, 'iby')
DELETE FROM t2 WHERE n * 2 > -30
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 11, 's'), (6, 3, -23, 'jpsc'), (0, 5, -1, 'sppdz')
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -38, NULL), (2, 5, NULL, 'rc')
UPDATE t1 SET name = name || 'uz' WHERE id <= v
INSERT INTO t1 (id, v, name) VALUES (17, -49, 'j'), (30, -42, 'fpsdk'), (20, NULL, 'czxi')
COMMIT
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (2, -32, 'izevy'), (33, -31, NULL)
BEGIN
SELECT id FROM t1 WHERE (name = 'f') AND (v >= 13)
SELECT k / -3, k % 7, s FROM t3 WHERE s IS NOT NULL
SELECT b FROM t2 WHERE c > c
INSERT INTO t1 (id, v, name) VALUES (-1, -20, 'nwco'), (40, 24, 'cfuu')
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 20, NULL), (5, 4, -44, 'a')
SELECT k + 2 AS al0, s FROM t3 WHERE (NOT (s <= s)) AND ((k = k) OR (k + 7 <= 6))
SELECT id, id AS al1 FROM t1 WHERE (name > name) OR (name <= name)
SELECT * FROM t1 WHERE id + 8 >= -36
SELECT b, n FROM t2 WHERE n <= a
DELETE FROM t2 WHERE c IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, 39, NULL), (36, -11, 'iyqz'), (13, NULL, 'zfq')
SELECT a, n AS al1, a FROM t2 WHERE c <> c
INSERT INTO t1 (id, v, name) VALUES (14, NULL, 'i')
DELETE FROM t2 WHERE c IS NULL
SELECT * FROM t1
SELECT * FROM t3 WHERE NOT ((k >= k) AND (s < s))
COMMIT
BEGIN
UPDATE t2 SET n = n + 9 WHERE n <= 44
SELECT k, k FROM t3
DELETE FROM t1 WHERE id <= v
DELETE FROM t3 WHERE s < s
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -22, 'det'), (0, 1, -6, 'cj')
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -36, 'oldh'), (1, 5, NULL, 'dxvh')
INSERT INTO t1 (id, v, name) VALUES (13, 49, 'irfbx'), (19, 19, 'tmuc')
UPDATE t3 SET s = 'zb' WHERE k < k
INSERT INTO t1 (id, v, name) VALUES (32, 19, 'nip')
INSERT INTO t3 (k) VALUES (7), (18), (20)
SELECT * FROM t2 WHERE NOT ((b <= -17) AND (a < -45))
INSERT INTO t1 (id, v, name) VALUES (19, 13, 'hwtnz'), (3, -22, 'le'), (29, 24, 'ygq')
COMMIT
DROP TABLE t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id, v + 9 AS al1, name FROM t1 WHERE id > -19
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (16, NULL), (9, 'oku')
COMMIT
SELECT k / 7, s FROM t3 WHERE k > k
BEGIN
SELECT * FROM t2 WHERE c IS NULL
INSERT INTO t3 (k) VALUES (27), (24)
UPDATE t2 SET n = n + 8
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -10, 'zzm'), (6, 4, NULL, 'xbts')
UPDATE t1 SET name = 'hwc' WHERE (id >= v) OR ((name >= name) OR (id > id))
SELECT k AS al0, s, k - 5 FROM t3
COMMIT
BEGIN
SELECT v FROM t1 WHERE (name < name) AND ((name IS NULL) AND (name IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (25, NULL), (27, 'wgeef')
UPDATE t3 SET s = s || 'ot' WHERE k > -26
SELECT 31, id AS al1 FROM t1
SELECT id % 7 AS al0 FROM t1 WHERE name = name
SELECT * FROM t3 WHERE k + 9 = -5
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (1)
SELECT s FROM t3
SELECT k, s, k FROM t3
SELECT * FROM t3 WHERE s || 'fcfw' >= 'j'
SELECT k - 9, s FROM t3 WHERE ((s <> 'zjjw') OR (k IS NOT NULL)) OR ((s <> s) AND ('lljp' || s <> 'cnc'))
DELETE FROM t3 WHERE NOT ((k > k) OR (s IS NULL))
DELETE FROM t1 WHERE (NOT (id % 7 <> 28)) AND ((name <= name) AND (id > id))
UPDATE t1 SET name = 'dmz', v = -28 WHERE id <> id
SELECT name FROM t1 WHERE (name = name) AND (NOT (id + 9 <> 37))
SELECT name, v FROM t1 WHERE name = name
INSERT INTO t3 (k, s) VALUES (30, NULL), (18, 'vle'), (8, NULL)
SELECT 39 FROM t3
COMMIT
BEGIN
UPDATE t1 SET v = v + 4, name = 'ij'
SELECT * FROM t2 WHERE (NOT (b + 9 <> -35)) OR ((c = c) OR (c || 'vphx' <= 'hf'))
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 38, 'buvrk'), (3, 4, NULL, 'uve'), (0, 3, -11, 'dqm')
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -17, 'o'), (6, 5, -14, 'nfs')
SELECT * FROM t2 WHERE (a <= n) OR ((b + 4 <> 27) OR (a * 3 > -20))
INSERT INTO t1 (id, v, name) VALUES (29, 24, 'btstg'), (7, 7, 'tnzs')
DELETE FROM t1 WHERE name = name
SELECT k FROM t3 WHERE k < 16
DELETE FROM t3 WHERE 'rdkyl' < 'sext'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = c || 'w' WHERE a = -8
SELECT c, c FROM t2 WHERE c <> c
UPDATE t3 SET s = 'qwn' WHERE k - 3 > 40
INSERT INTO t1 (id, v, name) VALUES (-3, -3, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 34, 'o'), (6, 3, -49, 'wssbd'), (3, 4, 45, 'lea')
SELECT * FROM t1 WHERE NOT (NOT (name IS NOT NULL))
SELECT * FROM t1 WHERE ((name IS NULL) AND (id % 2 = 46)) OR ((v IS NULL) AND (name = name))
UPDATE t2 SET c = c || 'tqlr', n = n % 2 WHERE NOT (c || 'itu' <= 'gas')
INSERT INTO t1 (id, v, name) VALUES (0, -8, 'yo'), (40, NULL, NULL), (30, 35, 'uyyl')
SELECT k AS al0 FROM t3 WHERE (k + 5 <> -18) OR (k + 1 <= 36)
COMMIT
BEGIN
UPDATE t1 SET v = -38, name = name || 'yuin' WHERE v > -22
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT k FROM t3 WHERE (s IS NULL) OR (s IS NULL)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t1
UPDATE t2 SET c = 'omnw', n = n % -3 WHERE ((b IS NOT NULL) OR (c || 'rgd' <= 'pclbn')) AND ((b = n) OR (n IS NULL))
UPDATE t1 SET v = v % 7 WHERE ((id + 3 <> -43) AND (name IS NULL)) OR (id - 4 >= 25)
SELECT id / -3 AS al0, v + 6 FROM t1
INSERT INTO t1 (id, v, name) VALUES (31, -33, 'wf'), (16, -3, NULL)
SELECT -3 AS al0 FROM t1 WHERE name IS NOT NULL
INSERT INTO t3 (k, s) VALUES (3, 'zgrcf')
ROLLBACK
UPDATE t2 SET n = n - 7 WHERE n * 2 = -24
BEGIN
DELETE FROM t1
UPDATE t3 SET s = s || 'naw' WHERE (k < k) OR (k <> k)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -18, 'p'), (1, 1, 34, 'i')
INSERT INTO t3 (k) VALUES (23), (28)
SELECT * FROM t1 WHERE (v < -11) OR ((name = name) OR (name IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (18, -14, NULL), (33, 20, 'qh'), (21, -5, 'p')
SELECT * FROM t3
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 1, 'wz'), (6, 2, 8, NULL), (3, 4, NULL, 'ubdw')
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t2 SET n = n + 8 WHERE c >= 'jwz'
SELECT k % 7 AS al0, s FROM t3 WHERE ((k <> k) OR (k >= k)) OR (s >= s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 31, 'efo')
SELECT * FROM t2 WHERE ((c > c) AND (b * 2 <= 38)) OR (n * 2 >= 42)
INSERT INTO t1 (id, v, name) VALUES (1, 26, 'ml')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE (NOT (s || 'j' <= 'vnzxe')) OR (NOT (k + 9 = 34))
COMMIT
SELECT s, k + 9 FROM t3
BEGIN
SELECT k + 9 FROM t3 WHERE NOT (s = s)
UPDATE t3 SET s = s || 'ibxqk'
DELETE FROM t2 WHERE (a <> n) OR (('lp' > 'vuwoh') OR (b <> n))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -49, 'jnjc'), (2, 1, -43, 'hhfag'), (0, 2, 11, 'oyxn')
DELETE FROM t3 WHERE k IS NULL
ROLLBACK
BEGIN
SELECT v + 5 FROM t1 WHERE id * 3 >= 21
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 15, 'ntfml')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -36, 'ni'), (6, 1, -22, 'ops')
UPDATE t2 SET c = c || 'xsa', n = 7
INSERT INTO t3 (k) VALUES (14)
SELECT * FROM t2
SELECT n % 7 AS al0, a AS al1 FROM t2 WHERE c <= c
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'm', n = n % -3
INSERT INTO t3 (k, s) VALUES (3, NULL), (25, 'izldb')
UPDATE t3 SET s = 'emsdf' WHERE (s || 'gtvx' <= 'q') OR (NOT (k <= -5))
INSERT INTO t3 (k, s) VALUES (5, 'kdqwj')
SELECT k FROM t3 WHERE k + 4 >= -14
INSERT INTO t1 (id, v, name) VALUES (11, -39, 'x')
COMMIT
BEGIN
SELECT * FROM t1 WHERE name <= 'vulz'
UPDATE t3 SET s = 'yds' WHERE k = 11
UPDATE t1 SET name = name || 'ew' WHERE v - 9 <= 50
INSERT INTO t1 (id, v, name) VALUES (38, NULL, NULL), (38, 38, 'c')
UPDATE t2 SET c = c || 'iat'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'rcers'), (2, 6, -37, 'q'), (6, 1, NULL, 'jiy')
DELETE FROM t3 WHERE s IS NOT NULL
INSERT INTO t3 (k, s) VALUES (7, 'u'), (9, 'pmr')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -14, 'xx')
BEGIN
UPDATE t1 SET v = v - 3
SELECT * FROM t3 WHERE (k % 7 > -46) AND ((k > k) OR (-9 <> 25))
DELETE FROM t2 WHERE n IS NOT NULL
SELECT name, name, 7 FROM t1
UPDATE t3 SET s = s || 'qnunh' WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (9, -23, 'rg')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
DELETE FROM t3 WHERE k < k
UPDATE t2 SET n = n % -3, c = NULL WHERE a - 8 = -28
SELECT * FROM t1 WHERE name > name
UPDATE t3 SET s = 'xez' WHERE (NOT (k = 5)) OR ((s || 'vqfn' = 'wwis') OR (s > s))
INSERT INTO t1 (id, v, name) VALUES (20, 47, 'kfj')
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -17, 'r'), (3, 1, -43, 'bq'), (0, 3, 7, 'ooomq')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'elug'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE k + 9 > 10
DELETE FROM t3 WHERE k % -3 > 16
SELECT name FROM t1 WHERE 'it' <> 'z'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT 20, k FROM t3 WHERE k = -25
SELECT * FROM t1 WHERE ((name <> name) AND (name || 'yhq' = 'u')) AND (name = name)
INSERT INTO t3 (k, s) VALUES (21, 'ugizg'), (21, 'nys')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET c = c || 'p' WHERE c = c
UPDATE t1 SET v = v - 6 WHERE ((name < name) AND (id <= v)) AND (id IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (29, 'xyxzo'), (5, 'lke')
SELECT name, v / 7 AS al1 FROM t1 WHERE name > name
SELECT n, a, c FROM t2 WHERE NOT (a > b)
SELECT id + 7 FROM t1 WHERE name IS NULL
INSERT INTO t1 (id, v, name) VALUES (12, NULL, 'v'), (27, 22, 'v')
SELECT k, k FROM t3 WHERE ((s >= s) AND (k + 5 < -20)) AND ('pd' || s >= 'adv')
UPDATE t3 SET s = 'shvzp' WHERE (s = s) OR (s >= s)
SELECT k FROM t3 WHERE ('lqc' || s <= 'gv') AND (NOT (k + 2 > 14))
ROLLBACK
BEGIN
UPDATE t2 SET c = c || 'c' WHERE NOT (c IS NULL)
DELETE FROM t3
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -31, 'mv'), (2, 5, 50, 'gpond'), (3, 6, -7, 'fte')
SELECT s, k - 4 AS al1 FROM t3 WHERE 'rhw' > 'xcr'
SELECT b, n / 7 FROM t2 WHERE (c > c) OR (NOT (b > a))
UPDATE t3 SET s = 'b'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 15, 'truz')
UPDATE t3 SET s = s || 'rtec'
SELECT v FROM t1
DELETE FROM t1 WHERE name >= name
DROP TABLE IF EXISTS t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id FROM t1 WHERE (v - 1 < -5) AND (name <= name)
UPDATE t3 SET s = s || 'rcnp' WHERE k < -9
SELECT c, n % 7 AS al1, a FROM t2 WHERE (a - 3 >= 7) AND (a IS NOT NULL)
SELECT * FROM t3 WHERE NOT ((k + 9 <= 17) AND (k + 5 >= -23))
SELECT b, a, a FROM t2 WHERE (c >= 'euw') OR ((n IS NOT NULL) AND (c >= c))
SELECT name, name FROM t1 WHERE name || 'b' <> 'nmva'
SELECT id, name FROM t1 WHERE id <= 20
ROLLBACK
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (3, NULL)
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (40, 33, 'uvxg')
UPDATE t1 SET v = 26 WHERE (NOT (v <> id)) OR (NOT (name IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (15, 43, 'sd')
SELECT k / -3 FROM t3 WHERE s >= s
INSERT INTO t1 (id, v, name) VALUES (30, 47, 'gajle')
SELECT * FROM t1 WHERE name || 'fbn' >= 'n'
INSERT INTO t3 (k) VALUES (20), (1)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (21, 'zewy')
SELECT -36, v FROM t1 WHERE ((name || 'we' <= 'm') OR (v < id)) OR ('zkyfa' >= 'a')
SELECT * FROM t3 WHERE k <> 9
DROP TABLE t3
UPDATE t1 SET name = name || 'vf', v = v - 2 WHERE name >= name
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT c FROM t2 WHERE (('iefg' = 'd') AND (c || 'itz' > 'farmn')) OR (b - 8 < 12)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET name = name || 'eez'
INSERT INTO t1 (id, v, name) VALUES (32, -38, 'tr'), (5, 18, 'kihqe')
SELECT s FROM t3
SELECT id % 7, id FROM t1 WHERE ((name <> 'iw') AND (id >= v)) AND (name IS NULL)
UPDATE t3 SET s = 'zzu' WHERE k IS NULL
DELETE FROM t1
SELECT id AS al0, name, v FROM t1 WHERE name = name
INSERT INTO t1 (id, v, name) VALUES (5, 15, NULL), (-4, 7, 'q'), (19, 45, NULL)
SELECT a / -3, n FROM t2 WHERE a > b
COMMIT
BEGIN
SELECT * FROM t1
ROLLBACK
SELECT c FROM t2
BEGIN
INSERT INTO t3 (k) VALUES (22), (26), (14)
SELECT * FROM t3 WHERE ((k >= k) AND (k < k)) OR (40 <= 37)
UPDATE t2 SET c = 'b', n = n - 4
UPDATE t2 SET c = 'ter', n = n + 5 WHERE b <= -28
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b, n FROM t2 WHERE ('dbd' < 'hvhmr') AND (a > 49)
COMMIT
BEGIN
UPDATE t2 SET n = n + 7, c = c || 'ppbc' WHERE ((c = c) OR (a > -1)) AND (c IS NOT NULL)
DELETE FROM t2
COMMIT
BEGIN
SELECT * FROM t2 WHERE ('biawt' <= 'vp') AND ('nto' || c <> 'pklu')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t2 SET n = n % -3 WHERE a IS NULL
SELECT * FROM t3 WHERE ('swgx' < 'tzvok') AND (34 >= 1)
SELECT n + 9, a % -3 AS al1 FROM t2 WHERE ((-34 <= -15) AND (a >= a)) OR (a + 3 = 32)
UPDATE t3 SET s = 'ua' WHERE k >= k
DELETE FROM t1 WHERE id = 17
UPDATE t3 SET s = s || 'ewzsj'
UPDATE t3 SET s = 'i' WHERE ((k + 6 < -13) OR (s IS NOT NULL)) AND ((k <= 1) AND (k <> -36))
INSERT INTO t3 (k) VALUES (15)
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (27, -6, 'km'), (24, 49, 'ycl')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT s, s, k FROM t3
UPDATE t2 SET c = c || 'hcy'
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -6, 'vrog'), (5, 5, NULL, 'jgfx')
BEGIN
SELECT 24, c FROM t2 WHERE c = c
INSERT INTO t3 (k, s) VALUES (5, NULL)
UPDATE t1 SET v = -14, name = name || 'ufgb'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT c, a FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -41, 'dzsov'), (2, 2, -28, 'nd'), (5, 4, 32, 'ewsw')
INSERT INTO t1 (id, v, name) VALUES (37, 15, NULL), (33, 28, 'uzepj')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 25, 'hcsm'), (1, 1, 23, 'zbxcg')
UPDATE t2 SET n = n - 9
UPDATE t3 SET s = s || 'plvai'
INSERT INTO t3 (k, s) VALUES (16, 'i'), (14, 'pm')
SELECT * FROM t1 WHERE (('aevcm' || name < 'wmkt') AND ('av' < 'yuiz')) OR (NOT (v + 5 = -23))
COMMIT
SELECT k + 3 AS al0 FROM t3 WHERE ((k IS NOT NULL) AND (k > k)) OR (NOT (k IS NOT NULL))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE ((s > 'r') AND ('ee' <> 'zomd')) AND (s >= s)
SELECT * FROM t3 WHERE k + 7 <> -7
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'kho'), (25, 'wcmaa'), (2, 'i')
INSERT INTO t3 (k) VALUES (18), (11)
UPDATE t1 SET v = v % 2 WHERE v = 47
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, NULL, 'oxb'), (3, 1, 44, 'fkv'), (5, 5, NULL, 'lwqml')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -16, 'bxpi'), (5, 2, 1, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 19, NULL), (4, 6, 41, 'h')
INSERT INTO t3 (k) VALUES (15), (4), (2)
INSERT INTO t1 (id, v, name) VALUES (34, 1, 'peckk'), (40, 22, 'oixhb')
UPDATE t3 SET s = s || 'kbccq' WHERE k = k
DELETE FROM t3 WHERE k - 2 = 27
SELECT * FROM t1 WHERE (('szry' || name <= 'vbbw') AND (id = v)) OR (name || 'pt' >= 'js')
SELECT * FROM t2 WHERE c IS NULL
SELECT * FROM t2
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 3, 'wqxam'), (5, 3, NULL, 'i'), (0, 0, 34, 'mxrs')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -2, 'ejd')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k - 6, k - 3 AS al1, 9 AS al2 FROM t3 WHERE 'nz' > 'bja'
UPDATE t3 SET s = s || 'ag' WHERE ((k IS NOT NULL) AND (s > 'hsdl')) OR ((k + 8 <= -18) AND (s >= 'ptyku'))
SELECT name FROM t1
DELETE FROM t3 WHERE ((k IS NOT NULL) OR (s IS NULL)) OR (k <= -28)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k + 5, k % 7 AS al1, k FROM t3 WHERE NOT ((s IS NOT NULL) AND (k - 4 > 3))
INSERT INTO t3 (k, s) VALUES (7, 'nivj'), (2, 'qpyia')
UPDATE t2 SET c = c || 'pllj' WHERE NOT ((a = n) AND (c >= c))
DELETE FROM t1
UPDATE t2 SET c = c || 'uts', n = n + 7
UPDATE t3 SET s = s || 'e'
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (0, 'jgd'), (28, 'l'), (6, 'kvsx')
DELETE FROM t3 WHERE k <= k
INSERT INTO t1 (id, v, name) VALUES (13, 30, 'tqrx'), (12, 9, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 35, 'lvls')
DROP TABLE IF EXISTS t2
SELECT * FROM t3 WHERE k > 0
INSERT INTO t3 (k, s) VALUES (9, 'ks'), (24, 'a')
SELECT k % -3, s FROM t3 WHERE k % 2 <= -1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT k AS al0, s FROM t3 WHERE NOT (s < s)
UPDATE t2 SET n = 20 WHERE (NOT (n = 20)) AND (NOT ('b' || c <> 'qr'))
SELECT k, k FROM t3 WHERE k IS NULL
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t3
INSERT INTO t1 (id, v, name) VALUES (10, -27, 'de'), (0, -15, NULL), (11, 26, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 3, 'rvhk'), (0, 2, -36, 'c'), (5, 3, 48, 'rtk')
SELECT k + 4 AS al0 FROM t3 WHERE ((k IS NULL) AND (s <= s)) AND (NOT (k - 7 = -49))
SELECT name, name, v / 7 FROM t1 WHERE name <= 'q'
SELECT k + 7, k / -3 AS al1, k - 7 FROM t3 WHERE NOT ((k - 3 < 26) OR (k + 6 <> 32))
INSERT INTO t1 (id, v, name) VALUES (39, -25, 'chmg')
DELETE FROM t2 WHERE NOT (NOT (c IS NULL))
DELETE FROM t3 WHERE ((k - 6 > 18) OR (k > k)) AND ((k IS NOT NULL) OR (k + 4 >= 30))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 15, 'zvl'), (0, 6, -38, 'gz'), (5, 4, 12, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -1, 'gxdyx'), (1, 6, 19, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n + 3, c = c || 'aq' WHERE NOT (n * 3 <= -27)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (6), (9), (8)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t2
SELECT * FROM t1 WHERE v + 9 < 42
INSERT INTO t1 (id, v, name) VALUES (-3, -33, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (15, 6, NULL)
BEGIN
UPDATE t3 SET s = 'nrx' WHERE s = s
UPDATE t3 SET s = 'so'
ROLLBACK
BEGIN
SELECT k, k AS al1 FROM t3 WHERE k + 5 >= 46
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, 'modvh'), (1, 0, 29, 'yfub'), (0, 1, -21, 'zhdk')
SELECT * FROM t3 WHERE NOT (k + 2 <= 10)
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'jt'), (6, 6, -12, 'zzcgx'), (6, 4, -39, 'le')
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (27, -2, 'd')
UPDATE t2 SET c = c || 'hxjcx', n = n - 5 WHERE ((n + 9 < 27) AND (c || 'ugg' > 'hccug')) AND (NOT (a % -3 >= 28))
DELETE FROM t3
DELETE FROM t3 WHERE NOT (s <= s)
INSERT INTO t3 (k, s) VALUES (21, 'lutyb'), (5, 'u'), (23, 'k')
COMMIT
DELETE FROM t2 WHERE (b < -2) OR ((c <= c) OR (c <= c))
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -12, 'aio'), (4, 0, -41, 'pro')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = NULL WHERE ((c IS NOT NULL) AND (c IS NOT NULL)) OR ((c IS NULL) AND (c || 'ydp' > 'svkgm'))
DELETE FROM t3 WHERE (NOT (k IS NOT NULL)) OR ((s || 'xxw' >= 'jez') OR (s <> 'zzsa'))
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (0, 'klfx')
UPDATE t2 SET n = n + 3, c = c || 'x'
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 46, 'ouhxp')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT 29 AS al0, name FROM t1 WHERE (v > 44) OR ('te' < 'zcqe')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 14, 'uqoc'), (2, 6, 48, 'sqqbc')
INSERT INTO t3 (k, s) VALUES (3, 'bdvyy'), (1, 'nfmg'), (30, 'd')
SELECT -45 FROM t2 WHERE (b <= -23) AND (b <= 47)
SELECT * FROM t1 WHERE ((id > v) AND (name > name)) AND (('s' >= 'xfy') OR ('jdyml' <> 'yxxv'))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, 38, 'nr'), (28, 8, 'x')
SELECT * FROM t3 WHERE k % -3 = -49
SELECT a, c, 6 FROM t2
INSERT INTO t1 (id, v, name) VALUES (9, -8, 'sljw'), (-3, -46, 'metlo'), (25, 29, 'rhtxm')
SELECT * FROM t2 WHERE n <> a
SELECT v AS al0 FROM t1 WHERE ('rhe' || name < 'gnpe') OR (id % 7 >= -33)
SELECT * FROM t3
SELECT * FROM t1 WHERE (NOT (v <= id)) AND (id * 2 <> 13)
UPDATE t1 SET name = 'sddbo', v = v + 5 WHERE (NOT ('wrl' <> 'gk')) OR ((id % -3 < 24) OR (name > name))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = name || 'a' WHERE v < id
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE ((s || 'vaef' >= 'irklb') OR ('qao' > 'p')) OR ((s <> s) OR (s < s))
UPDATE t3 SET s = s || 'p' WHERE 'fp' = 'sap'
DELETE FROM t1 WHERE NOT (id <= -35)
SELECT s, s, k FROM t3 WHERE NOT ((s >= s) AND (k IS NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (19, -13, 'gb'), (14, -11, 'umoq'), (36, 20, 'fgyl')
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 9, NULL), (1, 3, 7, 'lqquo')
SELECT * FROM t3 WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (-4, NULL, 'xcit'), (2, NULL, 'hod')
UPDATE t1 SET v = -33 WHERE (NOT (name > name)) OR ('d' || name <= 'swzlo')
INSERT INTO t1 (id, v, name) VALUES (17, -27, NULL), (22, -50, 'rhyxn'), (3, -5, 'szo')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT v / -3 AS al0, v, 44 FROM t1 WHERE ((v <= -24) OR (id <= 6)) OR ((name <> 'g') AND (4 = 27))
COMMIT
BEGIN
SELECT b, n + 6, a AS al2 FROM t2 WHERE NOT (a > a)
UPDATE t1 SET v = v % 3
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (15, 'rgj')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -44, 'kmfqe'), (3, 5, -15, 'fpivx'), (5, 1, 19, 'izbo')
UPDATE t2 SET n = n + 8, c = 'ooqc' WHERE (n > -30) OR (c IS NULL)
SELECT k, s FROM t3 WHERE NOT (NOT (k < k))
DELETE FROM t2 WHERE a > n
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t3 (k, s) VALUES (27, 'm'), (28, NULL), (26, 'hvx')
SELECT k + 5 FROM t3 WHERE NOT ((s < 'yc') OR (k > -4))
UPDATE t1 SET v = v % -3 WHERE (('ozk' || name <= 'iq') AND (id * 2 <> 47)) OR ((name <> 'd') AND (name = name))
SELECT c, b FROM t2 WHERE a = 39
UPDATE t1 SET name = 'm', v = -5
SELECT * FROM t1 WHERE id * 3 <= 45
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 24, 'maw'), (2, 0, -15, 'npwk')
UPDATE t3 SET s = 'ztk' WHERE k * 2 >= 35
INSERT INTO t3 (k, s) VALUES (9, 'mwllt'), (2, 'qegr'), (30, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -38, 'y')
UPDATE t1 SET v = v % 7 WHERE (NOT (name <> name)) AND (id - 1 >= 46)
SELECT k + 7, k AS al1 FROM t3 WHERE k - 5 > 0
COMMIT
BEGIN
SELECT b, 46, c FROM t2 WHERE (c > c) OR (a <> b)
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE name IS NULL
UPDATE t1 SET name = name || 'fdfj' WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (32, -23, 'nys'), (22, -10, NULL)
UPDATE t1 SET v = 44, name = 'jjkz' WHERE id = -7
SELECT * FROM t3 WHERE ((k + 3 < 26) AND (k IS NOT NULL)) AND (NOT (k = k))
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1
DELETE FROM t1 WHERE NOT (id * 3 < -48)
UPDATE t2 SET c = c || 'e', n = -2 WHERE (a > a) OR (NOT (n - 5 < -29))
SELECT * FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = name || 'hipd', v = v % -3 WHERE v > 29
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 14, 'odep')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE (v < v) OR (id % -3 <= -49)
COMMIT
SELECT k, k FROM t3 WHERE k + 1 <> -45
BEGIN
DELETE FROM t1 WHERE v % 2 <> -21
UPDATE t3 SET s = s || 'jj'
SELECT s FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, 'r'), (5, 6, 28, 'kl')
INSERT INTO t1 (id, v, name) VALUES (38, -5, 'dy'), (31, -29, 'wfpbp'), (34, -20, NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t1 SET v = v + 9, name = name || 'vbb' WHERE NOT (NOT (id >= id))
UPDATE t2 SET n = -46 WHERE NOT (b IS NULL)
SELECT name, name FROM t1 WHERE name || 'fvs' < 'si'
INSERT INTO t3 (k, s) VALUES (5, 'm'), (24, 'zcoke'), (7, 'zjc')
DELETE FROM t1 WHERE (NOT (name IS NULL)) AND (('qr' || name <> 'df') OR (id + 3 = 37))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (1, -2, 'rr')
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (29, 15, NULL), (32, -50, 'xda')
SELECT k + 4 AS al0 FROM t3 WHERE -28 > 46
UPDATE t3 SET s = 'elbs' WHERE (s < 'bk') AND (NOT (k % 7 < 8))
DROP TABLE IF EXISTS t3
SELECT name, name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 32, 'sk')
SELECT * FROM t2 WHERE b > 35
ROLLBACK
BEGIN
SELECT 18 AS al0 FROM t2 WHERE ((c >= c) AND (c <> c)) AND (c <> c)
SELECT k - 3 FROM t3 WHERE NOT (NOT ('qfg' >= 'iy'))
INSERT INTO t1 (id, v, name) VALUES (-4, -29, 'pz'), (-3, 31, 'gi')
INSERT INTO t3 (k, s) VALUES (6, 'liw')
SELECT -40 AS al0, k + 7, k / 3 AS al2 FROM t3 WHERE (NOT (k + 5 <> -37)) OR (NOT (s || 'o' <= 'mg'))
SELECT k FROM t3 WHERE s <= s
INSERT INTO t1 (id, v, name) VALUES (14, NULL, 'mlv'), (14, 14, NULL)
SELECT n, c FROM t2 WHERE 'vcd' || c <= 'w'
INSERT INTO t3 (k, s) VALUES (14, 'olcl'), (21, 't'), (8, 'l')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 12, 'ned'), (4, 1, 42, 'dzq')
SELECT * FROM t3 WHERE k <> 9
COMMIT
BEGIN
DELETE FROM t2
SELECT b % 7, a, n FROM t2 WHERE a <> -40
INSERT INTO t3 (k) VALUES (3), (24), (12)
SELECT name, id + 5 AS al1 FROM t1 WHERE ((v <> 13) AND (name IS NULL)) OR (v = id)
SELECT k / 7 FROM t3
UPDATE t3 SET s = 'kw' WHERE s > s
DELETE FROM t2 WHERE NOT ((n < n) OR (c <> c))
COMMIT
BEGIN
DELETE FROM t1 WHERE ('sejda' = 'mp') OR (id > id)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE NOT (NOT (s < 'fiti'))
UPDATE t1 SET v = -39 WHERE v < -40
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, 33, NULL), (29, NULL, NULL)
DELETE FROM t3
UPDATE t1 SET v = v + 1 WHERE v <= id
COMMIT
BEGIN
DELETE FROM t1 WHERE name IS NOT NULL
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (32, -15, 'u'), (34, 5, 'ik'), (11, -35, 'gy')
INSERT INTO t3 (k) VALUES (4)
SELECT 34 AS al0, k % 2, s FROM t3 WHERE (k IS NULL) AND (s <= 'a')
UPDATE t3 SET s = s || 'sup' WHERE k * 2 >= -33
SELECT c, b AS al1, b AS al2 FROM t2 WHERE (a <= a) OR (b <= -38)
UPDATE t2 SET c = c || 'nrb', n = n % -3 WHERE ((b IS NULL) OR ('nyo' = 'mca')) OR (n <= 4)
SELECT -38 FROM t1 WHERE (name > 'atx') OR (v > -3)
SELECT * FROM t3 WHERE k >= 12
UPDATE t3 SET s = 'zhy' WHERE NOT (k >= k)
SELECT k AS al0 FROM t3 WHERE ((k <= k) AND (s > 'u')) OR (NOT (s < s))
SELECT c, b FROM t2 WHERE (b >= b) AND (NOT (a >= b))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = name || 'vpn' WHERE name IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -4, 'bo')
INSERT INTO t3 (k) VALUES (24), (7)
UPDATE t3 SET s = s || 'r' WHERE s >= s
SELECT * FROM t2 WHERE 'ekv' || c <= 'k'
UPDATE t2 SET n = n - 2 WHERE n + 7 > -43
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 0, NULL), (2, 6, NULL, 'dhzbt'), (5, 5, 41, NULL)
DELETE FROM t3 WHERE k < k
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, NULL, NULL), (2, 5, 7, 'qpm')
SELECT s, k AS al1, 4 FROM t3
SELECT k FROM t3
SELECT c FROM t2 WHERE c IS NOT NULL
SELECT * FROM t2 WHERE NOT (b IS NULL)
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (22, 0, 'ury'), (25, -46, 'zifb'), (-5, 31, 'kx')
UPDATE t1 SET v = v + 1, name = 'cv' WHERE ((name || 'ap' = 'uab') OR (v IS NOT NULL)) AND (('c' || name <= 'tpn') AND (name IS NOT NULL))
UPDATE t1 SET name = name || 'hcr' WHERE ((name <> name) OR (v = v)) AND (('fxwt' || name <> 'qfg') OR (v % 2 <= -5))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'memvg'), (2, 6, NULL, NULL)
SELECT id AS al0 FROM t1 WHERE name || 'tczrm' <> 'rlf'
SELECT * FROM t3 WHERE NOT ((k = k) AND (k + 1 < -42))
INSERT INTO t1 (id, v, name) VALUES (20, 27, 'qwnw'), (6, -20, 'kvdlf'), (27, NULL, 'fqq')
INSERT INTO t1 (id, v, name) VALUES (8, -9, 'cei'), (-1, 25, 'czmb')
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -6, 'rhwyz'), (4, 4, -34, 'mbphh'), (6, 1, NULL, NULL)
INSERT INTO t3 (k, s) VALUES (29, 'xnd')
UPDATE t1 SET v = v % -3 WHERE (name < name) OR (id >= 27)
SELECT id AS al0 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -48, 'v')
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (26, -25, 'g'), (12, 9, 'cbr')
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 35, NULL), (4, 2, -50, 'lo')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DROP TABLE IF EXISTS t2
UPDATE t3 SET s = 'ngxvq' WHERE k > 13
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT -43 AS al0 FROM t2 WHERE (NOT (n <= n)) OR (b <= -15)
DELETE FROM t2 WHERE NOT ('jmn' <= 'b')
INSERT INTO t3 (k, s) VALUES (22, 'cptl')
UPDATE t1 SET name = 'witkp', v = v + 8 WHERE name = name
INSERT INTO t3 (k, s) VALUES (14, 'zl')
SELECT v + 1, v FROM t1 WHERE (NOT (name <> name)) OR (v >= id)
SELECT k % -3, k AS al1 FROM t3
DELETE FROM t1 WHERE (v + 9 <> -7) OR ((name < name) AND (name IS NULL))
INSERT INTO t3 (k) VALUES (12)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE NOT ((c || 'dzmd' <= 'deiqn') OR (c <= c))
SELECT b, c FROM t2 WHERE ((c <= c) AND (c || 'kv' >= 'mh')) OR ((b <> n) OR (c || 'd' = 'zvpvs'))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'chok')
SELECT b / 2 AS al0, a FROM t2 WHERE (c > 'sxblq') OR (n % -3 < 5)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -39, 'l'), (0, 2, -45, 'x'), (5, 1, 20, 'p')
SELECT * FROM t3 WHERE s <> s
SELECT * FROM t3 WHERE s <> s
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 13, NULL), (0, 4, 45, 'sr'), (6, 3, -40, 'dssn')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'dpu')
BEGIN
SELECT k FROM t3 WHERE s || 'jyx' > 's'
UPDATE t2 SET n = -21, c = 'fkahu' WHERE a >= -13
SELECT * FROM t2 WHERE n >= -28
ROLLBACK
BEGIN
SELECT * FROM t3 WHERE s > s
INSERT INTO t3 (k, s) VALUES (17, 'qyem')
DELETE FROM t2 WHERE ((c || 'uw' < 'sg') OR (c <> c)) OR ((b <> n) AND (c <= c))
SELECT k % -3, k AS al1, k / 7 FROM t3 WHERE ((k >= -8) AND (k = 4)) OR (NOT (k IS NOT NULL))
ROLLBACK
BEGIN
SELECT n, a AS al1 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -21, 'klyr'), (0, 2, NULL, 'zit')
SELECT k AS al0 FROM t3 WHERE NOT (NOT (k <> k))
SELECT k AS al0 FROM t3 WHERE s IS NOT NULL
DELETE FROM t3 WHERE NOT ((s < s) OR (k < 37))
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 17, 'c')
UPDATE t3 SET s = s || 'dwon' WHERE s || 'iqe' <> 'ad'
SELECT name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -46, NULL)
DELETE FROM t3 WHERE (NOT (s || 'el' > 'mx')) OR ((s <> s) AND (k >= k))
COMMIT
BEGIN
SELECT * FROM t1 WHERE (id <> -25) AND ('e' || name <= 'rejk')
DELETE FROM t1 WHERE name >= 'ooqo'
UPDATE t3 SET s = s || 'bfu'
UPDATE t2 SET c = 'zalv' WHERE (a = b) AND (NOT (a <> -22))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -24, 'zfvzv'), (6, 1, -10, 'mgv')
UPDATE t1 SET name = name || 'xifx', v = v - 7 WHERE (id >= -50) AND (v + 8 <> 49)
SELECT k, k AS al1, k FROM t3 WHERE k * 3 >= -39
INSERT INTO t3 (k, s) VALUES (23, 'hsx'), (2, 'wvct')
SELECT s, k, k / 7 FROM t3 WHERE s = 'sx'
UPDATE t2 SET n = n + 2, c = 'ah' WHERE a + 1 < -15
SELECT * FROM t2 WHERE (-34 <> 36) AND ((a <> b) OR (b IS NULL))
INSERT INTO t1 (id, v, name) VALUES (32, 13, 'qlzyn')
UPDATE t2 SET c = c || 'x', n = n + 5 WHERE ((b * 2 = -42) OR (b < b)) OR ((a IS NULL) OR (b % 3 >= 28))
UPDATE t3 SET s = s || 'xeaxx'
UPDATE t3 SET s = s || 'qqi' WHERE k IS NULL
COMMIT
SELECT * FROM t1 WHERE v % 7 > -16
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, -45, 'urrep'), (-2, -1, 'tnxq'), (-2, 41, 'cd')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -28, NULL), (2, 4, 27, 'wiprh')
SELECT b, n + 7 AS al1 FROM t2
INSERT INTO t1 (id, v, name) VALUES (19, -14, 'qtd'), (2, 28, NULL), (29, -4, 's')
INSERT INTO t1 (id, v, name) VALUES (4, 8, NULL), (33, 22, NULL)
SELECT * FROM t3 WHERE -34 > 7
SELECT * FROM t1 WHERE id + 1 <= -20
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 24, 'lveyi'), (4, 4, -17, 'jjzpz')
DELETE FROM t3 WHERE s >= 'nsruc'
SELECT * FROM t2 WHERE ((c IS NULL) OR (c IS NOT NULL)) AND ((-29 <> -27) OR ('y' || c < 'pwdw'))
SELECT * FROM t1 WHERE id + 1 <= 11
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, 'musyu'), (5, 6, -33, 'sojl')
UPDATE t2 SET n = n + 3 WHERE NOT ((c <= 'qsf') AND (c IS NULL))
INSERT INTO t1 (id, v, name) VALUES (22, 34, 'jb')
DELETE FROM t1 WHERE (name >= name) OR (id * 3 = -26)
SELECT * FROM t2 WHERE n <= a
UPDATE t1 SET name = name || 'osejy', v = v + 3 WHERE v - 9 <> -41
SELECT k + 3, k AS al1, k FROM t3
INSERT INTO t1 (id, v, name) VALUES (21, -34, 'be'), (-3, 39, 'lhi'), (15, -18, 'vuwrr')
SELECT 26, k % 2, k % 7 AS al2 FROM t3
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (9, 'p'), (11, 'zhou'), (13, NULL)
INSERT INTO t3 (k, s) VALUES (20, 'daotw'), (0, 'uczm')
UPDATE t2 SET c = c || 'vkdo', n = n + 4
INSERT INTO t3 (k, s) VALUES (6, 'kjmno'), (25, 'b')
COMMIT
BEGIN
UPDATE t2 SET c = c || 'xzgd', n = -3 WHERE ((c = c) OR (b % 7 < 31)) AND ((n <= 30) OR (c > c))
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 17, NULL), (5, 3, NULL, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2
UPDATE t2 SET n = n % 3, c = NULL WHERE (a <= n) OR (c IS NULL)
DELETE FROM t3
UPDATE t1 SET name = 'cc' WHERE NOT (NOT (name IS NOT NULL))
DELETE FROM t2
SELECT 25, k - 8, k / 2 AS al2 FROM t3 WHERE s > s
SELECT id AS al0 FROM t1 WHERE (name IS NULL) AND ((v <> v) AND (v IS NOT NULL))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v + 1 AS al0, 3, name FROM t1 WHERE NOT (NOT (name <= name))
SELECT c FROM t2
UPDATE t2 SET n = -13, c = c || 'zemck' WHERE (b <> -24) OR ((c <= c) OR (c <> 'fet'))
SELECT * FROM t1 WHERE ((name >= name) AND (name > name)) OR ((name <= name) OR (name >= name))
COMMIT
BEGIN
SELECT v AS al0, 44, id - 1 AS al2 FROM t1 WHERE ((id IS NOT NULL) AND (name IS NULL)) OR (id <> v)
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (3, 'un'), (1, 'wdjso')
UPDATE t2 SET n = n + 4
DELETE FROM t2 WHERE a + 4 <= 20
DELETE FROM t3 WHERE (k > 8) OR ((s || 'tnebs' <= 'dvnee') OR (s > s))
UPDATE t3 SET s = 'su' WHERE (('li' || s <> 'cr') OR (k % 2 < -6)) OR (NOT (k >= k))
SELECT k + 8 AS al0, k, k FROM t3 WHERE s > s
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT a AS al0, n AS al1 FROM t2
DELETE FROM t1 WHERE ((id > id) AND (name <> name)) AND (NOT (id <> v))
INSERT INTO t1 (id, v, name) VALUES (16, NULL, 'jeajn'), (-3, 33, 'l')
COMMIT
SELECT v AS al0 FROM t1 WHERE (NOT (v IS NOT NULL)) AND (name >= 'sewbh')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT v FROM t1 WHERE (name >= 'dh') AND (id - 8 <> 35)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 2, 'kceo')
SELECT n, c, b / -3 FROM t2 WHERE n - 6 <= -16
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -12, 'jt'), (6, 3, 6, 'qi'), (5, 1, 5, 'ienbx')
DELETE FROM t3 WHERE s >= s
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 25, 'ktntd'), (1, 5, -27, 'tl'), (6, 3, -2, 'cfmef')
SELECT k, k - 3 AS al1 FROM t3 WHERE 32 <> -48
SELECT a, n / 2, c FROM t2
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (15), (26), (7)
INSERT INTO t3 (k, s) VALUES (26, 'pw')
INSERT INTO t3 (k, s) VALUES (26, 'k'), (27, 'c')
COMMIT
SELECT * FROM t2
BEGIN
SELECT k FROM t3 WHERE (k <= -48) OR (s = s)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3 WHERE (s IS NOT NULL) AND ((k + 8 = -35) OR (s IS NOT NULL))
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (13, 'ap')
INSERT INTO t3 (k, s) VALUES (9, NULL), (6, 'aauvz'), (17, 'y')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (40, 50, 'utrvi'), (1, -43, 'fcg')
INSERT INTO t3 (k, s) VALUES (14, 'j'), (25, 'jxejz'), (8, 'rcnx')
SELECT * FROM t3 WHERE 'njwr' < 'aawua'
UPDATE t2 SET n = n - 5 WHERE a - 1 >= 38
UPDATE t2 SET n = n + 9 WHERE NOT (NOT (n <> 40))
SELECT * FROM t3 WHERE NOT ((k % -3 > 12) OR (s || 'pxft' <> 'ubn'))
SELECT v, name FROM t1 WHERE (NOT (id * 3 >= 10)) OR ((50 <> 0) OR (name <> name))
COMMIT
DELETE FROM t3 WHERE (k < k) AND (NOT (k IS NOT NULL))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (12, -20, 'akkh'), (25, -21, 'p')
SELECT * FROM t3 WHERE s <= s
SELECT b, b, a - 2 AS al2 FROM t2
INSERT INTO t3 (k) VALUES (20), (8), (17)
SELECT k % 2 FROM t3 WHERE (NOT (k >= k)) AND (s IS NOT NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t1 WHERE (NOT (id - 2 <> 10)) OR (id = 25)
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'n'), (39, 29, 'z'), (33, 0, 'c')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -24, NULL), (5, 4, -50, 'jy'), (2, 2, -6, 'wtvs')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 22, 'tvq'), (0, 1, -35, NULL), (1, 4, -5, 'kcltg')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -27, 'ieu'), (2, 1, NULL, 'wzy')
SELECT * FROM t1 WHERE ((name <> name) AND (v + 6 > 23)) AND (v <> id)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT c, n FROM t2 WHERE (NOT (n IS NULL)) OR (c <= c)
INSERT INTO t3 (k, s) VALUES (0, 'kpm')
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'ika'), (-4, -12, 'tk'), (1, -20, 'gx')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (22, NULL), (25, 'm')
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 2, 'zge'), (6, 1, NULL, 'mmieg')
UPDATE t2 SET n = 17, c = c || 'onwzx' WHERE n IS NULL
UPDATE t3 SET s = 'zi' WHERE ((s || 'kcan' <> 'wgb') OR (s IS NOT NULL)) AND (NOT ('aegwn' || s <> 'm'))
DELETE FROM t2 WHERE a > n
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT c FROM t2 WHERE c || 'crm' <> 'b'
DELETE FROM t3 WHERE NOT (s >= s)
SELECT * FROM t2 WHERE (NOT (n > a)) AND (c <> c)
INSERT INTO t1 (id, v, name) VALUES (40, 7, 'kbphw'), (22, -45, 'opcj'), (17, -2, 'tmdwk')
UPDATE t2 SET c = 'gwm' WHERE ((n IS NULL) OR (n * 2 <= 43)) AND (NOT (b + 4 <= 43))
INSERT INTO t1 (id, v, name) VALUES (27, 44, 'pwyca'), (16, NULL, 'lr'), (11, 27, 'vf')
SELECT * FROM t3 WHERE k >= -35
SELECT * FROM t2 WHERE NOT (a < -29)
COMMIT
DELETE FROM t1
BEGIN
DELETE FROM t1 WHERE id % -3 < 4
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -14, 'a'), (4, 1, 31, 'rb'), (0, 0, 26, 'hdxn')
ROLLBACK
BEGIN
DELETE FROM t3 WHERE k <> -21
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'btyer')
DELETE FROM t2
SELECT n, 38 AS al1 FROM t2 WHERE a % 3 <= 20
SELECT id % 7 AS al0, v, id % 2 FROM t1
INSERT INTO t1 (id, v, name) VALUES (17, 36, 'eec'), (11, 11, 'ykp'), (19, -3, 'yolb')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k, k FROM t3 WHERE ((k <> k) AND (k <> 35)) AND (k <= k)
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -45, 'vue')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
UPDATE t2 SET n = n % -3, c = c || 'fzwp' WHERE n <> 0
SELECT s, k + 8, k / -3 FROM t3
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'jhmt'), (4, 1, 17, 'mqfb')
SELECT * FROM t1 WHERE (name > name) AND (NOT (v < -38))
COMMIT
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
BEGIN
UPDATE t3 SET s = s || 'yazd' WHERE k >= k
SELECT -10 AS al0 FROM t1 WHERE (NOT (v IS NULL)) OR (v * 3 <> 35)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-2, -13, 'nw'), (1, 38, 'e'), (16, -30, 'k')
INSERT INTO t1 (id, v, name) VALUES (8, 36, 'rcmu')
INSERT INTO t1 (id, v, name) VALUES (14, 19, 'ncgr')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t2 WHERE (b IS NULL) AND (a > b)
DELETE FROM t2 WHERE (c = c) OR (b + 5 = -39)
UPDATE t2 SET c = c || 'owrd', n = 37
DELETE FROM t3 WHERE (k IS NOT NULL) AND ('nkpig' > 'p')
COMMIT
BEGIN
SELECT -1 AS al0 FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 34, 'uaze')
UPDATE t1 SET v = 41, name = 'z'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t1
COMMIT
BEGIN
UPDATE t3 SET s = 'vcmou' WHERE (NOT ('di' || s <= 'lgqhu')) AND (s || 'z' >= 'qk')
UPDATE t2 SET c = c || 'xjt' WHERE 20 > -34
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 11, 'dokky'), (1, 6, NULL, 'b')
INSERT INTO t1 (id, v, name) VALUES (30, 12, 'kpur'), (33, -6, 'w')
SELECT name FROM t1 WHERE (v IS NULL) AND ((-21 <> -12) OR (id IS NULL))
DELETE FROM t3 WHERE (NOT (k >= k)) OR ((k >= k) AND (s || 'sdf' > 'nztsy'))
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -50, 'vvkey'), (6, 1, 23, NULL), (2, 6, NULL, 'b')
SELECT c FROM t2 WHERE b < -13
SELECT b / 2, n AS al1, c FROM t2 WHERE a + 4 <> -35
DELETE FROM t1
DELETE FROM t3 WHERE (NOT (s || 'c' >= 'dw')) AND (k IS NOT NULL)
ROLLBACK
BEGIN
DELETE FROM t3 WHERE NOT (s IS NOT NULL)
DELETE FROM t2
SELECT * FROM t3 WHERE k IS NOT NULL
DELETE FROM t1
COMMIT
BEGIN
SELECT s, k + 1 AS al1 FROM t3 WHERE (NOT (k * 2 <= 7)) AND ((s <= s) AND (k - 2 < -28))
DELETE FROM t1 WHERE id IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 2, 'nhw'), (4, 1, -36, 'dku'), (2, 4, 4, 'oeszc')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -34, 'sn'), (4, 0, -21, NULL), (6, 4, -5, 'ne')
INSERT INTO t1 (id, v, name) VALUES (33, -29, NULL), (-5, 49, NULL)
INSERT INTO t1 (id, v, name) VALUES (6, 13, NULL), (21, -15, NULL)
SELECT * FROM t1 WHERE id * 3 > -23
SELECT * FROM t1 WHERE v < id
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -22, 'nunb')
INSERT INTO t3 (k, s) VALUES (17, 'pfe'), (3, 'q')
SELECT s FROM t3 WHERE ((k >= k) OR ('da' <= 'fiq')) AND ((k > k) AND (k < k))
COMMIT
INSERT INTO t3 (k, s) VALUES (9, 'qb'), (7, 'c')
DELETE FROM t2
BEGIN
INSERT INTO t3 (k, s) VALUES (27, 'ukv'), (10, 'k')
SELECT * FROM t2 WHERE c = c
SELECT k + 9 AS al0 FROM t3 WHERE s IS NOT NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT c FROM t2 WHERE ((c > 'op') AND (50 <= -15)) OR (c < 'p')
SELECT a, c FROM t2 WHERE a % 7 = -19
SELECT b, a, 21 FROM t2 WHERE b + 6 >= -29
UPDATE t2 SET c = c || 'io' WHERE n % 3 <> -5
UPDATE t3 SET s = 'nh' WHERE 'hf' || s < 'rlmot'
COMMIT
BEGIN
UPDATE t3 SET s = 'xqhgu'
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-5, -11, 'ux')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT s, k FROM t3 WHERE k >= k
SELECT c, 34 AS al1 FROM t2 WHERE NOT (c <> c)
SELECT * FROM t3 WHERE k >= k
INSERT INTO t3 (k, s) VALUES (4, 'd')
SELECT * FROM t1 WHERE ((name < name) OR (v <= v)) OR (NOT (id < -38))
COMMIT
SELECT id FROM t1 WHERE id <> id
DELETE FROM t2 WHERE 'yqs' < 'nqa'
BEGIN
INSERT INTO t3 (k, s) VALUES (28, NULL), (25, 'jhgb'), (28, 'y')
DROP TABLE IF EXISTS t1
SELECT * FROM t1
UPDATE t3 SET s = s || 'k' WHERE k IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'gj')
INSERT INTO t3 (k, s) VALUES (18, 'zrtyx'), (13, 'm'), (6, 'ioxy')
UPDATE t3 SET s = s || 'agrpi'
UPDATE t3 SET s = 'zyi'
SELECT * FROM t3 WHERE ((s || 'qv' >= 'yvzy') AND (s IS NOT NULL)) OR ('grn' || s < 'vqd')
DELETE FROM t2 WHERE (NOT (n = -50)) OR ((a <> 0) AND (c <= c))
UPDATE t2 SET c = c || 'mlfp', n = -31 WHERE NOT (n + 7 > 48)
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -35, 'xjrl'), (6, 1, NULL, 'j'), (1, 3, -44, 'wnd')
COMMIT
BEGIN
UPDATE t1 SET name = name || 'ws' WHERE id <= -43
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k AS al0, k, k - 9 FROM t3 WHERE (k IS NULL) OR (NOT (s >= s))
UPDATE t2 SET n = -9, c = c || 'fp' WHERE (NOT (a + 2 <= -10)) OR ('gvm' || c < 'p')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 40, 'gwfnn'), (4, 5, 28, 'zqwt')
SELECT * FROM t1
SELECT s, k, k FROM t3 WHERE ((k >= k) AND (k <= k)) OR (s <> s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (40, 21, 'kgj')
SELECT name FROM t1 WHERE ((id <= id) AND (id > -16)) AND (name IS NULL)
INSERT INTO t1 (id, v, name) VALUES (24, -6, 'res')
UPDATE t1 SET name = name || 'yuxc' WHERE name IS NOT NULL
DELETE FROM t2
ROLLBACK
SELECT n FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
BEGIN
UPDATE t1 SET name = name || 'c' WHERE v IS NOT NULL
UPDATE t1 SET name = 'lxyzb' WHERE ((v >= v) OR (v > id)) AND ((v * 3 <= -13) OR ('pk' || name >= 'f'))
INSERT INTO t1 (id, v, name) VALUES (-4, 50, 'vv'), (22, -6, 'ym')
DROP TABLE IF EXISTS t3
SELECT name FROM t1 WHERE name = name
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k AS al0, k FROM t3
DELETE FROM t2
DELETE FROM t1
INSERT INTO t3 (k) VALUES (27)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
SELECT c, c FROM t2 WHERE 'qn' || c > 'lgk'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id AS al0, name FROM t1 WHERE (name || 'reg' < 'glan') OR (name >= name)
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -7, 'yb')
DELETE FROM t2 WHERE (NOT (c <> c)) AND (NOT (a <= a))
INSERT INTO t1 (id, v, name) VALUES (25, -27, 'sqw'), (40, NULL, 'fqfg'), (18, NULL, 'x')
SELECT a + 9 AS al0, n AS al1, n FROM t2 WHERE ((c < 'adbne') OR (c <= c)) OR (NOT ('onii' || c >= 'zudg'))
SELECT k AS al0, s FROM t3 WHERE (k > k) AND (s <= s)
SELECT * FROM t2
UPDATE t1 SET v = v - 9 WHERE (NOT (name > name)) OR ((name || 'g' > 'tq') AND (v >= 33))
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -19, NULL), (2, 4, 19, 'bjbog'), (2, 5, 33, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, NULL), (0, 3, 40, 'y')
UPDATE t1 SET name = 'f'
INSERT INTO t1 (id, v, name) VALUES (2, -17, 'alrfo')
INSERT INTO t1 (id, v, name) VALUES (5, 4, 'xdyf'), (18, NULL, 'rdjsm'), (33, 26, 'g')
UPDATE t3 SET s = 'jfba' WHERE (NOT (k <= 39)) OR (NOT (k <> -30))
SELECT b, b, -25 AS al2 FROM t2 WHERE NOT (NOT (a > -6))
SELECT k, k, s FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -15, 'hw'), (3, 3, 36, 'kfxi'), (0, 0, -31, 'ulbci')
INSERT INTO t1 (id, v, name) VALUES (17, NULL, 'tpxp')
SELECT b AS al0 FROM t2
INSERT INTO t3 (k, s) VALUES (0, 'ox'), (9, 'hh')
COMMIT
SELECT a, c FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (6, 'por'), (26, 'dd'), (3, 'uz')
DELETE FROM t2 WHERE c <> c
SELECT id - 5 FROM t1 WHERE ((id + 4 <> -6) AND (id > -12)) AND ((v + 3 >= 40) OR (id = v))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, 9, 'iun'), (37, 15, 'ezrh'), (33, -21, 'zoe')
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 39, 'ka')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 46, 'l')
UPDATE t3 SET s = 'jl' WHERE ((s <> s) AND (k <> 49)) OR (k - 6 >= -32)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 12, NULL)
SELECT name, id + 3 FROM t1 WHERE (NOT (id IS NULL)) AND (id <> -40)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 3, NULL)
DROP TABLE IF EXISTS t2
UPDATE t3 SET s = s || 'o'
SELECT name, name FROM t1 WHERE name < name
INSERT INTO t3 (k, s) VALUES (8, 'i'), (20, 'vrlzt'), (7, 'sxahx')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b, n + 5, a AS al2 FROM t2 WHERE a * 2 < -36
SELECT b FROM t2
UPDATE t1 SET v = v % 3 WHERE (name > name) AND (NOT ('a' > 'ccxgp'))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n FROM t2 WHERE b IS NULL
INSERT INTO t1 (id, v, name) VALUES (20, NULL, 'kwqw'), (21, -30, 'hji'), (36, NULL, 'eyfnw')
SELECT id, name FROM t1 WHERE v IS NULL
SELECT c, b FROM t2 WHERE c > c
SELECT * FROM t1 WHERE ((v > -36) AND (id % 3 < 9)) AND (NOT (name < name))
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 34, NULL)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'wxsyl')
DELETE FROM t2 WHERE c || 'sk' <> 'mgli'
INSERT INTO t1 (id, v, name) VALUES (17, -14, NULL), (38, 16, 'h')
SELECT k AS al0, s FROM t3 WHERE ((k > -27) OR (k <> k)) AND (k + 1 <= -9)
INSERT INTO t3 (k, s) VALUES (7, 'rbl')
SELECT * FROM t1 WHERE ((name || 'gz' = 'f') OR (name <= name)) OR ((name <> name) OR (name > name))
COMMIT
SELECT * FROM t1
BEGIN
SELECT k + 9, k / 7, k / 7 FROM t3 WHERE NOT ((s <> 'ud') AND (s = s))
UPDATE t1 SET v = 48, name = 'jsj'
SELECT * FROM t1 WHERE v - 4 <= 19
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 27, NULL), (3, 4, 15, 'w')
DELETE FROM t1 WHERE (id % 7 > 27) AND ((name = name) AND (name IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (17, 25, 'qzezx')
DELETE FROM t3
DELETE FROM t2 WHERE 'dmi' > 'odbx'
UPDATE t1 SET name = name || 'nl', v = 4 WHERE (id IS NOT NULL) OR (NOT (id - 2 > 50))
COMMIT
DELETE FROM t1
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 1, NULL), (4, 1, NULL, 'vb')
UPDATE t3 SET s = 'lma' WHERE s IS NOT NULL
UPDATE t2 SET c = 'hx', n = n % 2 WHERE c IS NULL
DELETE FROM t1 WHERE ('ieihw' > 'xosjd') AND (name <= name)
UPDATE t2 SET n = n + 4, c = c || 'uzrpd'
DELETE FROM t3 WHERE (k % 3 <> -9) AND (s < 'xvbux')
INSERT INTO t1 (id, v, name) VALUES (3, -28, 'jfo'), (13, -7, 'cvsdl'), (35, -34, 'zo')
UPDATE t1 SET v = v - 6, name = 'rtm' WHERE ((18 < -46) AND (name IS NOT NULL)) OR ((id + 9 >= -21) AND (v > 21))
UPDATE t1 SET name = 'i' WHERE name IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = s || 'gafou' WHERE (s < s) AND (('kf' >= 'ysl') OR (s || 'f' < 'xoyvf'))
UPDATE t1 SET name = 'peb', v = -15 WHERE id = -24
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -10, 'fdy'), (1, 6, -35, 'zcnvo'), (1, 4, 45, 'xmny')
INSERT INTO t3 (k, s) VALUES (14, NULL), (0, 'rq')
UPDATE t1 SET name = name || 'mjebc'
INSERT INTO t3 (k) VALUES (1), (14)
DELETE FROM t3 WHERE NOT ((k > 11) AND ('v' >= 'vqrza'))
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -12, NULL), (3, 1, -1, 'um')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'ijiyy', v = v - 9
UPDATE t3 SET s = 'l' WHERE (s < 'tvnr') OR (k IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (18, -13, 'vhl'), (18, -23, NULL), (31, -31, 'nclxh')
SELECT k, k + 8 AS al1, s FROM t3
UPDATE t3 SET s = s || 'udf'
SELECT id, id FROM t1 WHERE (v > id) AND ((id >= -33) AND (name IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE v * 3 > -3
INSERT INTO t3 (k, s) VALUES (30, 'xz')
UPDATE t2 SET n = n - 4
DELETE FROM t3 WHERE s || 'lfj' <= 'lehbn'
INSERT INTO t3 (k, s) VALUES (23, 'jtam'), (15, NULL), (30, 'juad')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (27, -22, NULL), (3, -15, 'cmkss'), (-1, 47, 'p')
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'ikvwv'), (6, 'mqe')
INSERT INTO t3 (k, s) VALUES (24, 'pxsfa')
DELETE FROM t2 WHERE NOT (('dq' || c > 'zww') OR (c || 'fsy' > 'upsxy'))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE NOT (v < 14)
SELECT * FROM t3
SELECT n AS al0 FROM t2
INSERT INTO t3 (k) VALUES (12), (18), (7)
UPDATE t1 SET v = -36 WHERE v = -13
DELETE FROM t3 WHERE s < s
SELECT v FROM t1 WHERE (NOT (name IS NULL)) AND (name > name)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, -36, 'njy'), (27, -1, 'lobt'), (11, -44, 'tqlqm')
SELECT k - 9, 23 FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -41, NULL), (1, 5, NULL, NULL)
SELECT * FROM t2 WHERE (NOT (a + 6 < -38)) AND (NOT (b <= -8))
SELECT c FROM t2 WHERE NOT ((n * 2 = 23) OR (c IS NOT NULL))
SELECT k % -3 AS al0, k AS al1, k FROM t3 WHERE s IS NOT NULL
SELECT id + 2, name, v FROM t1
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t2 WHERE (c = 'f') OR (NOT (c IS NULL))
SELECT k, k + 7 FROM t3 WHERE (('wbuh' > 'xm') AND (s <> s)) AND (k + 9 = 7)
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (8, 'fj'), (20, 'p')
COMMIT
BEGIN
UPDATE t3 SET s = 'nfisp' WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'k'), (6, 3, -37, 'ruk')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (36, NULL, NULL), (18, -34, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v + 1, id FROM t1 WHERE name = name
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -11, 'wu'), (1, 0, 35, 'jbkr')
INSERT INTO t3 (k) VALUES (8), (3)
DELETE FROM t3 WHERE s IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (27, 'bgk'), (16, 'os')
UPDATE t2 SET n = 49, c = c || 'g' WHERE (n - 1 <= 24) AND ((b + 3 = -16) OR (n > a))
INSERT INTO t1 (id, v, name) VALUES (0, -12, 'ejo')
DROP TABLE IF EXISTS t1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT s FROM t3 WHERE s = 'mnjpc'
SELECT s, k % 7, k - 4 AS al2 FROM t3 WHERE (NOT (-26 > 7)) OR ((-2 >= 35) AND (s > s))
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 11, 'hrd'), (0, 3, NULL, 'o'), (1, 2, 43, 'cnonp')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 32, 'h'), (4, 3, -21, 'mghw')
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (1, NULL, NULL), (5, -44, 'wnf'), (4, -48, 'xgpwn')
UPDATE t2 SET n = n + 1 WHERE c >= c
UPDATE t3 SET s = s || 'ftuz' WHERE (k % 3 < 9) AND ((k <> k) AND (k <> k))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -18, NULL)
UPDATE t3 SET s = s || 'pgk'
UPDATE t3 SET s = 'wtxyg' WHERE NOT (s <= s)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (20, 47, 'jn'), (37, -48, 'b'), (37, 42, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (24, 'pai')
UPDATE t2 SET n = n - 7
UPDATE t3 SET s = 'gnora' WHERE k IS NOT NULL
COMMIT
UPDATE t2 SET n = n % 2 WHERE b < b
DELETE FROM t3
BEGIN
SELECT a FROM t2 WHERE a = 14
DELETE FROM t1
UPDATE t2 SET c = c || 'o' WHERE a < a
UPDATE t2 SET c = NULL WHERE (NOT (b + 2 > 37)) OR ((b IS NOT NULL) OR (44 >= -7))
UPDATE t2 SET n = n + 7, c = c || 'zwzc' WHERE NOT (c <= c)
INSERT INTO t3 (k) VALUES (29)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v FROM t1 WHERE ((-12 = -4) AND (name <= name)) AND ((v * 2 >= 11) OR (id <> v))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t3 SET s = 'k'
INSERT INTO t1 (id, v, name) VALUES (-1, -21, 'x'), (20, -38, 'ag'), (-1, 39, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -24, 'zl'), (6, 0, -10, 'i')
SELECT n + 4, b - 6, c FROM t2 WHERE n <= 32
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 43, NULL), (2, 3, -48, 'h'), (1, 6, 2, 'rne')
INSERT INTO t3 (k, s) VALUES (12, 'zsuuc'), (18, 'h')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE c >= c
SELECT name, v + 9 AS al1, v - 6 AS al2 FROM t1
INSERT INTO t1 (id, v, name) VALUES (-1, 40, 'ab'), (38, -9, 'erd')
UPDATE t1 SET name = name || 'r', v = v + 3
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (3, 'ox'), (24, 'ejb'), (20, 'ywk')
UPDATE t3 SET s = s || 'milom' WHERE (k <= k) AND (s < s)
SELECT * FROM t1
UPDATE t2 SET c = 'll' WHERE NOT ((b % 3 <> -48) OR (c IS NULL))
INSERT INTO t3 (k, s) VALUES (13, 'pq'), (9, 'dlc')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (12, 5, 'k'), (36, 50, 'v')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 47, 'nh'), (6, 6, 3, 'lqsti')
UPDATE t1 SET name = name || 'ku', v = v + 3 WHERE (NOT (v + 6 > -36)) OR (id < 25)
INSERT INTO t3 (k, s) VALUES (7, 'x'), (0, 'f')
SELECT * FROM t2 WHERE NOT (NOT (n * 3 > 50))
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -6, NULL), (4, 5, 0, 'fwbw'), (6, 5, 40, 'zuwyy')
SELECT c FROM t2 WHERE NOT ((c < c) AND (n = -14))
UPDATE t3 SET s = s || 'zl' WHERE k <> 43
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'tmy' WHERE (id >= 40) AND (id >= id)
DELETE FROM t3 WHERE (k % 7 > -12) AND (NOT (s IS NULL))
UPDATE t2 SET n = n + 5, c = c || 'ub'
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -5, NULL), (0, 5, 16, 'pyy')
INSERT INTO t1 (id, v, name) VALUES (32, 34, 'cpc'), (23, -36, 'uy'), (24, 26, 'ttp')
SELECT name FROM t1 WHERE v + 5 > 44
DELETE FROM t2 WHERE (c <> c) AND (c > c)
INSERT INTO t1 (id, v, name) VALUES (12, -3, 'ch'), (34, 1, 'o'), (9, NULL, 'jpoy')
UPDATE t2 SET n = n + 4, c = NULL WHERE n > 15
DELETE FROM t2 WHERE NOT (NOT (a % 7 <= -11))
INSERT INTO t3 (k) VALUES (9), (3)
SELECT name, id, name FROM t1 WHERE id <> -5
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (36, NULL, 'bknm'), (23, 31, 'rcz')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'o'), (29, 'bldfr')
SELECT * FROM t3 WHERE s < s
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t3 (k, s) VALUES (30, 'xxsir')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (13, 'ufs'), (20, 'yqaq')
UPDATE t1 SET name = NULL WHERE ((id + 5 <> 8) AND (id IS NOT NULL)) OR ((id < id) AND (v * 2 < 19))
UPDATE t2 SET c = c || 'w', n = n + 9 WHERE ((a > a) OR (c >= c)) AND (n + 8 >= 16)
SELECT * FROM t2
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (12, -24, 'ow'), (-1, 42, NULL)
INSERT INTO t3 (k) VALUES (15), (14)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET v = 36 WHERE (NOT (v <> -23)) OR (NOT (name <> name))
COMMIT
BEGIN
SELECT v, name, id FROM t1 WHERE v <= 30
UPDATE t1 SET v = v % 7, name = name || 'dafc' WHERE NOT (name IS NOT NULL)
SELECT k, k, s FROM t3 WHERE NOT (k + 4 < -10)
ROLLBACK
BEGIN
UPDATE t3 SET s = s || 'km'
UPDATE t3 SET s = s || 'yrv' WHERE (NOT (-45 < -43)) AND (NOT (k <> k))
SELECT name, v + 7 FROM t1 WHERE 'mzxa' <> 'crabj'
INSERT INTO t3 (k, s) VALUES (22, 'nq'), (28, 'lqisk')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -8, 'rcujj')
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (34, -25, 'boed')
ROLLBACK
SELECT n % 3 AS al0 FROM t2
BEGIN
DROP TABLE t1
SELECT c, n + 2 AS al1, n FROM t2 WHERE (NOT (b < b)) AND (NOT (c >= c))
SELECT * FROM t2 WHERE ((b < -19) AND (a <= n)) AND (n = n)
UPDATE t2 SET c = c || 'g', n = n % 3 WHERE c < c
SELECT * FROM t3 WHERE (k IS NULL) OR (NOT ('t' < 'fpjc'))
SELECT name FROM t1 WHERE ((name = name) AND (v > v)) OR (id = 42)
COMMIT
BEGIN
DELETE FROM t3 WHERE NOT ((s || 'rklt' <= 'rmf') AND (13 <= 34))
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'n'), (36, 41, 'ws'), (10, NULL, 'dbezm')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -30, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 40, 'es'), (5, 0, NULL, 'ol')
COMMIT
BEGIN
SELECT n % 7 AS al0 FROM t2
INSERT INTO t1 (id, v, name) VALUES (14, 3, 'u'), (8, -15, 'dn')
SELECT k % 3 FROM t3 WHERE NOT ((k + 6 >= 38) AND (k = -43))
UPDATE t1 SET v = v % 7, name = 'bvu' WHERE (v < 27) OR (id >= 9)
DELETE FROM t2 WHERE NOT ((c || 'bx' >= 'stq') AND (31 = -15))
INSERT INTO t3 (k) VALUES (27), (8)
SELECT s, s FROM t3 WHERE ((k < -18) AND (k > k)) OR (NOT (k IS NULL))
UPDATE t1 SET v = v - 7, name = name || 'hxul' WHERE name = name
UPDATE t1 SET name = 'jbvq', v = v + 1
SELECT id + 4, name FROM t1 WHERE (id < 48) AND ((name < name) OR (id + 9 <> 50))
SELECT n FROM t2 WHERE ((a >= n) OR (a - 2 >= -45)) AND ((b * 3 = 34) AND (c < 'pqv'))
INSERT INTO t3 (k, s) VALUES (7, 'dnpel'), (17, 'ec')
COMMIT
DELETE FROM t2 WHERE (NOT (c <> c)) AND (n % 3 <> -31)
BEGIN
SELECT * FROM t1
UPDATE t2 SET n = n % 2 WHERE c IS NOT NULL
SELECT b AS al0, a, n FROM t2 WHERE ((b + 1 <> -43) AND (b >= a)) AND ((a IS NULL) OR (b IS NULL))
SELECT n, c, c FROM t2 WHERE ((n = 0) AND (c = c)) AND (NOT (n * 2 <= -29))
SELECT * FROM t1 WHERE ((v > -43) OR ('ww' || name < 'hdkwa')) OR ((name = name) OR (id = -4))
UPDATE t1 SET v = v - 9
COMMIT
BEGIN
SELECT k - 5, k + 1 AS al1, k FROM t3 WHERE s IS NULL
DELETE FROM t1
INSERT INTO t3 (k) VALUES (5), (7), (12)
UPDATE t3 SET s = s || 'dsjwe' WHERE k < -22
COMMIT
SELECT k FROM t3 WHERE s || 'mxtd' > 'rx'
BEGIN
SELECT * FROM t3 WHERE k < -7
SELECT c, c, n AS al2 FROM t2 WHERE (NOT (a <> 11)) OR (NOT (a - 4 <> -36))
UPDATE t1 SET name = name || 'aqwt' WHERE name <> name
SELECT c, b % -3 FROM t2 WHERE n % 2 < -27
UPDATE t3 SET s = s || 'fbxg' WHERE 'wogm' > 's'
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -45, 'gluik'), (5, 6, 26, 'wg'), (4, 6, NULL, 'd')
INSERT INTO t3 (k, s) VALUES (9, NULL), (15, 'm')
INSERT INTO t3 (k) VALUES (25), (25)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 48, 'up')
SELECT s, -48 AS al1, k % 7 AS al2 FROM t3
SELECT v - 4, v, name FROM t1 WHERE v - 8 < -50
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 36, 'nwqzn'), (3, 5, 49, 'yv')
INSERT INTO t3 (k) VALUES (20)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, -46, 'qzq'), (5, NULL, 'mmb')
UPDATE t1 SET name = name || 'q' WHERE id = id
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 7, NULL), (1, 0, NULL, 'v'), (1, 0, -43, 'xkcrz')
SELECT name, v FROM t1 WHERE v = v
INSERT INTO t1 (id, v, name) VALUES (30, 13, 'q'), (20, -1, 'ezhn'), (29, 30, 'iaz')
UPDATE t2 SET n = n - 7, c = 'eu' WHERE 'fi' || c <> 'j'
DELETE FROM t3 WHERE ((k > 39) AND (s || 'fym' <> 'urcar')) OR ((k + 1 < 7) AND (k = k))
COMMIT
BEGIN
SELECT 31, k AS al1 FROM t3 WHERE NOT (k * 3 >= -37)
INSERT INTO t1 (id, v, name) VALUES (21, -12, 'si')
INSERT INTO t1 (id, v, name) VALUES (11, 43, NULL), (27, -29, 'qfbec')
SELECT * FROM t3 WHERE (NOT (k - 4 <= -38)) AND (NOT (s <= s))
ROLLBACK
BEGIN
DELETE FROM t2
UPDATE t3 SET s = s || 'tv' WHERE s = s
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -23, 'lq'), (3, 3, -37, 'qabpv')
UPDATE t2 SET c = c || 'hgxf', n = 34 WHERE n <= a
SELECT b % 2 FROM t2 WHERE (n IS NULL) AND (a <> a)
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 50, 'pv'), (2, 3, NULL, 'zfzlg'), (4, 4, 26, 'nyzl')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (7, 'vmd'), (18, 'dm')
SELECT * FROM t2 WHERE b + 6 = -49
INSERT INTO t3 (k, s) VALUES (21, 'olv'), (6, NULL), (0, 'qiq')
INSERT INTO t3 (k, s) VALUES (22, NULL), (18, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 43, NULL)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t2 SET n = n + 2, c = 'ytnmk'
SELECT * FROM t3 WHERE NOT ((s < s) AND (s >= 'eg'))
SELECT id / -3, name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 23, NULL)
UPDATE t3 SET s = 'zdso'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (11, NULL, 'mvng'), (24, -17, 'j'), (10, 28, 'gfcg')
INSERT INTO t1 (id, v, name) VALUES (-1, -16, NULL), (19, 22, 'sbgm'), (34, -47, 'bvrf')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t1 WHERE v IS NOT NULL
UPDATE t1 SET v = v % 3, name = 'g' WHERE id + 3 > 35
SELECT id, id FROM t1 WHERE 'zeny' || name <> 'ahw'
DELETE FROM t3 WHERE k IS NULL
INSERT INTO t3 (k, s) VALUES (10, 'zuep')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 35, 'yqvqq'), (2, 0, NULL, 'tcokc')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -49, NULL)
UPDATE t3 SET s = 'nxjzr' WHERE (('ttnlz' || s > 'gb') OR (k <> 14)) AND (k <> k)
SELECT name, v % 7, id FROM t1
DELETE FROM t1 WHERE (('kwj' = 'ut') OR (name >= name)) OR (NOT (name > name))
INSERT INTO t3 (k) VALUES (25)
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 36, 'jhxy'), (4, 4, NULL, 'e')
SELECT 20 AS al0, id FROM t1 WHERE name < name
UPDATE t1 SET v = v + 7, name = name || 'gt'
SELECT n, c FROM t2 WHERE c IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (11, 19, 'zlnji')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = s || 'mnr'
SELECT k + 7 FROM t3 WHERE NOT (k - 4 <> 5)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, -36, 'zp'), (25, 15, 'xyr')
INSERT INTO t3 (k) VALUES (19)
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, NULL, 'u'), (5, 0, NULL, NULL)
SELECT id / -3, name, id FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -36, 'vc'), (2, 2, 34, 'ehnw')
UPDATE t1 SET v = v - 6, name = name || 'xf'
SELECT * FROM t1
SELECT k + 3 AS al0 FROM t3
SELECT k - 5, k, k AS al2 FROM t3 WHERE (k * 3 <= -23) AND (k >= k)
COMMIT
BEGIN
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -13, NULL), (3, 6, -31, 'nlgua'), (4, 0, -9, 'axa')
ROLLBACK
DROP TABLE IF EXISTS t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id + 8, name, name FROM t1 WHERE (('lmp' || name <> 'dbb') OR ('jkf' || name < 'xplz')) OR (NOT (name || 'pjvwc' <> 'j'))
ROLLBACK
BEGIN
SELECT k FROM t3
INSERT INTO t1 (id, v, name) VALUES (-4, 5, 'mlo'), (8, -49, 'q')
DELETE FROM t2 WHERE n <= n
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -35, 'hyi')
UPDATE t1 SET name = name || 'cwia'
UPDATE t1 SET name = 'tu', v = v + 5
DELETE FROM t1 WHERE (NOT (id <= 16)) AND (v <> 47)
ROLLBACK
BEGIN
SELECT k % 2 AS al0, k % 7, s FROM t3 WHERE NOT (NOT (k IS NULL))
UPDATE t1 SET v = v - 5 WHERE NOT (v + 8 = 0)
COMMIT
UPDATE t2 SET c = 'x', n = n - 4 WHERE ((c >= c) OR (-16 < -2)) OR ((a > 14) OR (-1 < 23))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE NOT (NOT (a <> n))
SELECT k % -3 AS al0 FROM t3 WHERE s IS NULL
INSERT INTO t1 (id, v, name) VALUES (39, 47, 'nek'), (39, -29, 'yog'), (10, -7, 'dedtr')
INSERT INTO t1 (id, v, name) VALUES (35, 26, 'khoma'), (32, 0, 'whsit'), (10, -12, 'jaihf')
UPDATE t1 SET v = v + 4, name = NULL WHERE 'czwm' = 'gu'
DELETE FROM t3 WHERE (s IS NOT NULL) AND (k = k)
SELECT a % 2 AS al0, b, b + 3 FROM t2 WHERE c || 'r' > 'w'
UPDATE t1 SET name = 'hxyq', v = v + 6 WHERE v <> v
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 41, 'byn')
SELECT b / -3 FROM t2 WHERE b IS NOT NULL
DELETE FROM t1 WHERE ((id < id) OR (id > -8)) AND ((name <> name) OR (name IS NOT NULL))
COMMIT
BEGIN
SELECT * FROM t1 WHERE (NOT (v < v)) AND (v < 46)
UPDATE t2 SET n = 46, c = 'yfvrz'
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -34, NULL), (4, 5, -45, 'vu')
INSERT INTO t3 (k, s) VALUES (27, 'w')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT n AS al0, b, n FROM t2 WHERE ((c IS NULL) AND (a IS NULL)) AND (b = a)
DELETE FROM t3 WHERE (s < s) AND ((s > 'ynb') OR ('teutm' > 'ng'))
UPDATE t3 SET s = 'yx'
COMMIT
INSERT INTO t3 (k, s) VALUES (29, 'mdhmz')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-5, NULL, 'zzqln'), (-2, NULL, 'vgo'), (17, -43, 'ff')
DELETE FROM t2 WHERE -23 = 22
SELECT * FROM t3 WHERE ((k * 2 = 33) OR (k = k)) OR (('t' < 'oc') AND (s <= s))
DELETE FROM t3
SELECT n AS al0, b + 4 FROM t2 WHERE a IS NOT NULL
SELECT k AS al0, k + 4 FROM t3 WHERE NOT ((k - 2 >= 41) OR (s IS NOT NULL))
SELECT k % -3, s, s FROM t3
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, NULL, 'px'), (1, 6, -24, 'em'), (5, 5, 5, 'kq')
UPDATE t2 SET c = c || 'q' WHERE NOT ((b IS NULL) AND (b >= b))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 23, 'vkbm'), (5, 4, NULL, 'oi'), (5, 5, -27, 's')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, -44, 'nc')
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 50, NULL)
INSERT INTO t3 (k) VALUES (2), (23), (19)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -41, 'qynh')
SELECT c FROM t2 WHERE b - 4 = -43
COMMIT
BEGIN
SELECT id AS al0 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, 'rtzj'), (0, 1, -47, 'gumz'), (4, 3, 28, 'y')
SELECT c, a, n FROM t2 WHERE a IS NULL
SELECT name FROM t1 WHERE id + 8 > -28
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET n = n + 7, c = 'cpsj' WHERE c IS NOT NULL
SELECT v / 7, id FROM t1 WHERE NOT (NOT (id IS NOT NULL))
SELECT n, a AS al1, n FROM t2
DELETE FROM t2 WHERE (NOT (b <> -49)) AND (n >= n)
COMMIT
INSERT INTO t3 (k) VALUES (4), (13)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'up')
INSERT INTO t3 (k, s) VALUES (14, NULL), (11, 'qj')
SELECT 6 AS al0, k, k FROM t3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, -14, 't')
DELETE FROM t1 WHERE ((id IS NOT NULL) AND (name <= name)) AND ((name IS NULL) OR (v >= -35))
SELECT id, name, v AS al2 FROM t1 WHERE name = 'cz'
SELECT v FROM t1
DELETE FROM t3 WHERE s <= s
SELECT n, c FROM t2 WHERE 'xphx' = 'j'
INSERT INTO t3 (k, s) VALUES (25, 'ie'), (7, 'adkn'), (30, 'ql')
INSERT INTO t1 (id, v, name) VALUES (33, -28, 'tdg'), (1, -29, NULL), (16, -26, 'lcymk')
INSERT INTO t3 (k) VALUES (24), (5)
SELECT * FROM t3 WHERE ((k = 8) OR (s = s)) AND (s < s)
UPDATE t3 SET s = 'sdi' WHERE s = s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, -48, 'mca'), (37, 28, 'en'), (18, -12, 'd')
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -41, 'mpgrv'), (0, 3, -28, 'mmwsw')
DELETE FROM t3 WHERE k % 7 > -40
SELECT name FROM t1
SELECT v, id, id FROM t1 WHERE v < 31
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, NULL, 'tcfy'), (5, 3, 8, NULL), (5, 0, 10, 'hxe')
INSERT INTO t1 (id, v, name) VALUES (5, -10, 'vcq')
DELETE FROM t3
DELETE FROM t2
ROLLBACK
BEGIN
SELECT k, s FROM t3 WHERE (s || 'nay' < 'o') OR (('og' || s <= 'vhpy') OR (s < s))
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 15, 'ixiw'), (6, 5, 13, 'lc')
UPDATE t2 SET c = 'xvei' WHERE b IS NULL
UPDATE t1 SET name = name || 'mf'
UPDATE t3 SET s = s || 'xfmdn' WHERE 'og' > 'dwdm'
UPDATE t3 SET s = s || 't' WHERE (NOT (k > k)) AND (NOT (s IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 20, NULL)
UPDATE t2 SET c = c || 'delxb'
INSERT INTO t1 (id, v, name) VALUES (4, -9, 'sc'), (4, -47, 'qb'), (3, NULL, 'uv')
COMMIT
SELECT id + 4 FROM t1 WHERE v = v
BEGIN
SELECT k, k % 7, k FROM t3
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t2 WHERE b <= 26
DELETE FROM t3 WHERE k <= -27
SELECT * FROM t3
COMMIT
BEGIN
UPDATE t2 SET c = 'ne', n = n - 5 WHERE -36 = 21
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, NULL, 't'), (5, 1, 13, 'kpg')
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (25, -36, 'pghd')
UPDATE t3 SET s = 'a' WHERE s > s
COMMIT
UPDATE t3 SET s = 't'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (18, 'pfc'), (30, 'i')
SELECT * FROM t2 WHERE (c || 'ry' <> 'rzdy') AND (NOT (b IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 38, 'mz')
DELETE FROM t1
UPDATE t2 SET n = n % 3, c = 'm'
UPDATE t1 SET name = name || 'kzn' WHERE NOT (NOT (v + 7 > -19))
UPDATE t3 SET s = s || 'zowma' WHERE (NOT (s <> s)) AND (s IS NOT NULL)
SELECT name, id + 5 FROM t1 WHERE (id - 5 <> 28) OR ((v + 4 > -31) AND (name >= name))
UPDATE t1 SET v = 40 WHERE v <> 5
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT c, n, b FROM t2 WHERE (b < b) OR (a > -48)
SELECT id / 2 AS al0, id / 2, id FROM t1 WHERE id < id
UPDATE t2 SET c = 'e' WHERE (c || 'wqju' < 's') OR ((c < c) AND (c > 'pqih'))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, NULL, 'sxw'), (2, 2, -7, 'qjox')
INSERT INTO t3 (k, s) VALUES (11, 'pk')
SELECT s, k, k + 2 FROM t3 WHERE s = s
INSERT INTO t3 (k, s) VALUES (13, 'zl'), (3, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -39, NULL), (1, 5, 15, 'xrpm'), (4, 4, 12, 'ks')
UPDATE t1 SET name = 'dreh', v = v + 5 WHERE NOT (v + 9 = -9)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE (c >= c) OR (b % 7 < -36)
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, NULL, NULL), (0, 3, 47, 'hwsuo'), (6, 5, 10, 'ugmyz')
SELECT s FROM t3 WHERE s >= s
UPDATE t1 SET v = v + 6
SELECT n - 7 AS al0 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v + 6 AS al0, v - 3 FROM t1
SELECT n + 5 FROM t2 WHERE NOT (c || 'ygzgj' <> 'o')
INSERT INTO t1 (id, v, name) VALUES (0, 39, 'nxrch'), (-3, -19, 'zowsy'), (38, -29, 'byr')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1
SELECT b, a AS al1, n FROM t2 WHERE (NOT (c = c)) OR (b IS NOT NULL)
DELETE FROM t2 WHERE n % 3 = 46
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT n - 9 AS al0, -35 FROM t2
UPDATE t2 SET c = 'mexn', n = n % -3 WHERE (NOT (b IS NULL)) OR ((a - 3 > -17) AND (b IS NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2 WHERE c IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 16, 'oo'), (1, 1, NULL, 'cf'), (1, 0, -25, 'p')
SELECT k - 8 AS al0 FROM t3 WHERE (NOT (s > s)) OR (k >= k)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (21, 25, 'ct')
BEGIN
INSERT INTO t3 (k, s) VALUES (12, 'rtfz'), (0, 'jdetk'), (22, NULL)
DELETE FROM t3 WHERE s > s
COMMIT
BEGIN
DELETE FROM t2 WHERE a * 2 > 27
DELETE FROM t3
COMMIT
BEGIN
UPDATE t1 SET name = name || 'yuv', v = v % 2
COMMIT
BEGIN
SELECT 29, s, k AS al2 FROM t3 WHERE (NOT (k - 1 = 48)) OR (s IS NOT NULL)
SELECT * FROM t1 WHERE ((name < name) OR (id - 7 <= -44)) OR ((v * 2 <= 49) AND ('nk' >= 'u'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -49, NULL)
UPDATE t3 SET s = s || 'vgjcc' WHERE k < -29
UPDATE t3 SET s = s || 'xne' WHERE NOT (NOT (k < k))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE ((name IS NOT NULL) OR (v * 3 <> 34)) OR ((v <> 48) OR (name <> 'jhg'))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (2, NULL, 'h')
DELETE FROM t3
UPDATE t3 SET s = s || 'gx' WHERE s = s
UPDATE t1 SET v = 20 WHERE NOT (NOT (name > 'zfp'))
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (5, 44, 'exjtj'), (35, 29, 'pt')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (34, 2, 'bg'), (16, -16, 'xl')
UPDATE t2 SET c = c || 'g' WHERE (b IS NULL) OR ((b <> a) OR (b IS NULL))
INSERT INTO t3 (k) VALUES (0), (17), (6)
BEGIN
UPDATE t3 SET s = 'z'
UPDATE t1 SET name = 'pv', v = v + 1 WHERE (name <= name) OR ((name IS NOT NULL) AND (id > 12))
DELETE FROM t1 WHERE (name = name) AND ((name IS NULL) OR (v <> v))
DELETE FROM t2 WHERE (n > -41) AND ((b > n) OR (n = a))
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (2, 'c'), (3, NULL), (10, 'wb')
COMMIT
UPDATE t2 SET c = c || 'tkktn' WHERE c < c
BEGIN
SELECT * FROM t3 WHERE 'dog' = 'digv'
SELECT b AS al0, c FROM t2 WHERE a = n
COMMIT
SELECT * FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id, name, v FROM t1 WHERE name < name
COMMIT
INSERT INTO t3 (k) VALUES (22)
SELECT id / 3 AS al0, v + 3 FROM t1 WHERE name <> 'uj'
UPDATE t1 SET name = 'ee' WHERE ((name < name) AND (name > name)) OR ((id > 29) OR (name >= name))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'fgrwp'), (4, 1, -22, 'eova')
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 45, NULL), (5, 4, 16, 'osoar')
BEGIN
INSERT INTO t3 (k) VALUES (23), (14), (9)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -11, 'puz')
SELECT * FROM t1 WHERE v < id
SELECT id, id + 6 FROM t1
SELECT k / 2 AS al0 FROM t3 WHERE NOT ((k <= k) OR ('ov' = 'skjme'))
SELECT -6, k AS al1, k FROM t3 WHERE (k <> k) OR ((s || 'oh' > 'dowh') OR (s = 'lpytl'))
SELECT k FROM t3 WHERE k + 5 = -3
SELECT n FROM t2 WHERE (n = a) AND (a <= -34)
UPDATE t2 SET c = c || 'drg', n = n - 1 WHERE b <> n
INSERT INTO t3 (k, s) VALUES (10, 'mloe')
COMMIT
BEGIN
SELECT c, c, c FROM t2 WHERE 't' = 'gsw'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t1 SET name = name || 'y', v = v % 2 WHERE NOT ((name <> name) OR (v IS NOT NULL))
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT id, id, id + 1 FROM t1 WHERE (v - 3 <> 12) AND (name IS NULL)
INSERT INTO t1 (id, v, name) VALUES (15, 12, 'jfbe'), (35, -12, 'a')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
BEGIN
UPDATE t3 SET s = 'pjkt' WHERE NOT ((s > s) OR (k IS NOT NULL))
COMMIT
SELECT k FROM t3 WHERE k IS NULL
BEGIN
SELECT * FROM t3 WHERE k = k
SELECT v FROM t1
UPDATE t3 SET s = 'wmb'
SELECT c, n, n + 8 FROM t2 WHERE n <> n
INSERT INTO t1 (id, v, name) VALUES (22, -46, 'pypw'), (23, -9, 'no')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, NULL, 'mro'), (5, 3, -23, 'hh')
UPDATE t1 SET name = name || 'tja', v = v + 6 WHERE NOT (v <= v)
INSERT INTO t1 (id, v, name) VALUES (26, -1, 'jyf'), (-2, NULL, 'mfi')
UPDATE t2 SET n = n + 2, c = 'u'
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'bn'), (32, -13, 't'), (16, -28, 'lzxrm')
SELECT * FROM t3 WHERE k < -32
SELECT * FROM t3
UPDATE t1 SET v = v - 6, name = name || 'spn' WHERE NOT ((id > 21) OR (v > -49))
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -5, NULL), (1, 0, NULL, NULL), (3, 3, 19, 'sskp')
INSERT INTO t1 (id, v, name) VALUES (7, -34, 'ksb'), (11, -6, 'wh')
DELETE FROM t2 WHERE c || 'y' <> 'dwio'
INSERT INTO t3 (k, s) VALUES (16, 'nw'), (0, 'jexm')
INSERT INTO t1 (id, v, name) VALUES (35, 31, 'zn'), (18, -16, 'qmzr')
SELECT v, v - 8, v % 7 AS al2 FROM t1
UPDATE t1 SET v = v % 2, name = 'xep' WHERE (('ohkon' || name >= 'ci') OR (v % 3 <> -14)) AND (NOT (name IS NULL))
SELECT k - 7 AS al0 FROM t3 WHERE k >= -32
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT s FROM t3 WHERE k > -44
COMMIT
BEGIN
SELECT * FROM t3 WHERE (s <= 'j') OR (NOT (k + 6 <= 4))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -13, 'ir'), (1, 5, -5, NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DROP TABLE IF EXISTS t1
INSERT INTO t1 (id, v, name) VALUES (29, -6, 'uc'), (0, -34, 'twnz'), (24, 9, 'cnk')
SELECT * FROM t2
UPDATE t1 SET v = v + 3, name = 'd' WHERE NOT (v % 2 > -8)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t3 WHERE (('c' || s <> 'wry') AND (s IS NOT NULL)) AND (k IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (9, 8, 'im')
COMMIT
SELECT k, s FROM t3 WHERE ('xk' || s = 'vgc') AND (k - 4 = 10)
BEGIN
DELETE FROM t1 WHERE ((id = -22) OR (v >= 30)) OR (NOT (name = name))
INSERT INTO t1 (id, v, name) VALUES (38, -30, 'vu'), (7, 1, 'oawrn'), (35, NULL, 'lmnav')
INSERT INTO t1 (id, v, name) VALUES (28, 17, 'nup'), (40, -50, 'y')
SELECT s, k, -19 AS al2 FROM t3 WHERE s = s
SELECT 5 AS al0, b FROM t2
INSERT INTO t1 (id, v, name) VALUES (6, NULL, 'drcuq'), (1, 12, NULL)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -22, 'ya'), (0, 0, NULL, 'hatlj')
INSERT INTO t3 (k, s) VALUES (24, 'fzraa')
UPDATE t2 SET c = 'cyqxh', n = 9
INSERT INTO t1 (id, v, name) VALUES (11, -37, NULL)
UPDATE t1 SET name = 'hysq', v = v % 7 WHERE id * 3 >= 39
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, NULL, 'vrzg')
INSERT INTO t1 (id, v, name) VALUES (8, 8, 'hiscj')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT k FROM t3
INSERT INTO t3 (k, s) VALUES (23, 'k')
DELETE FROM t3 WHERE NOT ((s <= 'e') AND (s = s))
COMMIT
BEGIN
SELECT * FROM t1 WHERE name IS NULL
UPDATE t1 SET name = name || 'qeg', v = 19 WHERE id + 6 = 28
DELETE FROM t1 WHERE NOT ((v <> 12) AND (27 <= -35))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t1 SET v = v % 3, name = name || 'v' WHERE ((id - 9 < -28) OR (name <= name)) OR (name IS NOT NULL)
SELECT v, name FROM t1 WHERE (('f' >= 'xrhvf') AND (name || 'fjnca' <> 'f')) AND (('bz' || name <= 'm') AND (id <> v))
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (18)
UPDATE t3 SET s = 'dqpvz' WHERE ('us' = 'i') OR (k > k)
SELECT id, name, id FROM t1
SELECT a AS al0 FROM t2 WHERE a % -3 < -26
SELECT k, k, k FROM t3 WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 50, 'zc'), (1, 0, 44, 'n'), (6, 2, 25, 'v')
UPDATE t3 SET s = 'cufkf' WHERE k IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 21, 'uecb'), (0, 1, -49, 'fwgrq')
SELECT a, c, c FROM t2 WHERE ((n = n) AND (c IS NOT NULL)) OR ((b IS NULL) OR (c = c))
SELECT n - 8 AS al0 FROM t2 WHERE NOT (NOT (a IS NOT NULL))
SELECT * FROM t2
SELECT c, b FROM t2 WHERE c <= c
SELECT id / 3 AS al0, id / 3 AS al1 FROM t1 WHERE v < 48
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 0, 'hwrrf'), (5, 2, -41, 'au')
COMMIT
UPDATE t1 SET name = 'ibx', v = -12
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'ucw' WHERE (k = k) OR (NOT (k IS NOT NULL))
DELETE FROM t1
UPDATE t1 SET v = -24, name = name || 'hqr' WHERE NOT ('cw' = 'amban')
COMMIT
SELECT v FROM t1
BEGIN
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'd'), (-5, 15, NULL), (9, -16, NULL)
DELETE FROM t3 WHERE (('ij' || s > 'yr') AND (k > 4)) OR (NOT (k <> -23))
SELECT v FROM t1 WHERE NOT ('sd' >= 'ltqih')
SELECT * FROM t2 WHERE c IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, -2, 'y'), (15, 32, 'fcur')
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -34, 'hzrp'), (4, 1, 43, 'vtlbi')
INSERT INTO t3 (k, s) VALUES (12, 'okugl'), (7, 'rs'), (17, 'lwxfc')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -22, NULL)
UPDATE t1 SET name = 'k', v = v - 6 WHERE NOT ('nzck' || name <> 'vwki')
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 10, 'w'), (0, 0, -33, 'x')
COMMIT
BEGIN
SELECT * FROM t1 WHERE id + 2 = -28
SELECT b FROM t2
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET name = name || 'hx'
UPDATE t3 SET s = 'w' WHERE (k = -19) OR (NOT (k IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n + 5, c, a FROM t2 WHERE NOT (b <> 17)
INSERT INTO t3 (k, s) VALUES (25, NULL), (5, 'pae'), (26, 'oox')
DELETE FROM t3 WHERE k IS NULL
SELECT id - 4, id FROM t1 WHERE NOT ((id < v) AND (name <= 'm'))
SELECT c, n AS al1, n FROM t2 WHERE b - 4 = -32
SELECT * FROM t1 WHERE NOT ((v + 7 < 17) OR (v > v))
SELECT b AS al0, b % -3 FROM t2 WHERE (a >= 34) AND (NOT (a * 3 > 22))
SELECT s, k FROM t3 WHERE ((s IS NULL) AND ('kwkvb' || s > 'qestn')) AND ((k + 1 > -32) AND (k IS NOT NULL))
SELECT c, n + 9, c FROM t2 WHERE ((n <> 2) AND (a <> n)) AND ((n < n) AND (c IS NOT NULL))
SELECT k AS al0 FROM t3 WHERE (NOT (k >= k)) OR (k < 48)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (0, 'g'), (26, 'k'), (12, 'g')
DELETE FROM t3
UPDATE t2 SET c = c || 'qf' WHERE 'snt' <= 'ds'
INSERT INTO t3 (k, s) VALUES (1, 'jxnj'), (16, 'jgz')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -37, 'mf'), (3, 3, 44, 'yye')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (15, 'fa'), (9, 'q'), (26, 'aeg')
UPDATE t2 SET n = n + 5, c = 'j'
INSERT INTO t3 (k, s) VALUES (5, 'qd')
SELECT id FROM t1 WHERE id + 2 = 18
INSERT INTO t3 (k, s) VALUES (1, 'a')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n, a, c FROM t2 WHERE a - 2 >= 5
INSERT INTO t3 (k, s) VALUES (19, 'gsaf'), (15, 's'), (22, 'e')
DELETE FROM t3 WHERE NOT ((k <= -14) AND (s <= s))
SELECT v % 2, id, id FROM t1
UPDATE t2 SET n = n % 3, c = c || 'k' WHERE ((c < c) AND (c >= 'kjysr')) AND (n >= -4)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET c = 'sd', n = n + 6 WHERE n >= n
INSERT INTO t1 (id, v, name) VALUES (32, 45, 'mdoh'), (24, NULL, 'mp')
UPDATE t1 SET name = name || 'adkl' WHERE ((v < 43) OR ('rfo' || name < 'vqyu')) AND ((id IS NULL) AND (name IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (-2, -32, 'bvoo'), (8, 2, NULL)
COMMIT
BEGIN
SELECT id AS al0, name FROM t1 WHERE (name = name) OR (NOT (v <> id))
SELECT name, id AS al1, id - 2 AS al2 FROM t1
SELECT id % -3, v - 4 FROM t1 WHERE NOT (name = name)
SELECT n, n + 6 AS al1 FROM t2 WHERE (c IS NULL) OR ((c = c) OR (n <> b))
DROP TABLE IF EXISTS t2
DELETE FROM t2 WHERE n <> -25
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (4, 'mb'), (26, 'ye'), (24, 'l')
INSERT INTO t3 (k, s) VALUES (10, NULL)
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t2
DELETE FROM t3 WHERE k = k
UPDATE t3 SET s = 'jjzdo'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE k = k
INSERT INTO t1 (id, v, name) VALUES (29, 24, 'qh')
DELETE FROM t1 WHERE name <> name
INSERT INTO t3 (k, s) VALUES (7, 'i')
INSERT INTO t1 (id, v, name) VALUES (6, 7, 'evl')
SELECT name FROM t1 WHERE ((v < id) OR (id IS NULL)) OR (name >= name)
UPDATE t2 SET n = n - 3, c = c || 'hzgq' WHERE c < 'c'
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 25, 'x')
SELECT * FROM t2 WHERE ((c <> c) OR (b < b)) OR (a - 1 >= -48)
SELECT c, n, -36 AS al2 FROM t2
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT name, v AS al1, v FROM t1 WHERE name IS NOT NULL
SELECT id, id FROM t1 WHERE NOT (id - 8 <= 33)
DELETE FROM t1 WHERE name IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -10, NULL), (5, 4, 13, 'bgfj'), (4, 6, 3, 'frcga')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 37, 'qd')
COMMIT
BEGIN
SELECT k, k FROM t3 WHERE ('r' > 'chz') OR (k >= k)
SELECT * FROM t3 WHERE k - 6 < -22
SELECT b % 7 FROM t2 WHERE n + 8 <= -12
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (28, 'bmyxd'), (2, 'k'), (5, 'vk')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v FROM t1 WHERE ((id = 11) OR (name >= name)) AND ('vr' < 'exv')
INSERT INTO t1 (id, v, name) VALUES (18, -1, 'igat'), (14, -30, NULL)
DELETE FROM t3 WHERE ('s' > 'xk') OR (NOT (s IS NOT NULL))
INSERT INTO t3 (k) VALUES (13), (12), (18)
DELETE FROM t2 WHERE NOT ((c || 'zephi' < 'rwe') AND (45 > -15))
SELECT * FROM t2 WHERE c || 'msolx' >= 'ciql'
INSERT INTO t1 (id, v, name) VALUES (33, -13, NULL)
SELECT * FROM t1
INSERT INTO t1 (id, v, name) VALUES (25, 9, 'pz')
INSERT INTO t1 (id, v, name) VALUES (21, 42, 'obv')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
SELECT s FROM t3 WHERE k = 6
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -32, 'jp'), (4, 1, 48, 'xzpq'), (6, 4, -19, 'ubqha')
SELECT a FROM t2
UPDATE t1 SET name = 'zb' WHERE ((id IS NOT NULL) AND (name >= name)) OR (id + 3 = 38)
SELECT 5 AS al0, id + 7 AS al1 FROM t1
DELETE FROM t3 WHERE k + 5 <= 26
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT c FROM t2
INSERT INTO t3 (k, s) VALUES (11, 'i')
SELECT id, name FROM t1 WHERE (NOT (-24 <> 14)) AND ((id < id) AND (name = name))
DELETE FROM t2 WHERE b IS NULL
SELECT * FROM t1 WHERE NOT (id <> 42)
DROP TABLE t1
UPDATE t1 SET v = v - 2 WHERE NOT ((name < name) OR (name < name))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE ((s <> 'wtwww') OR (-25 > -47)) OR (k IS NOT NULL)
DELETE FROM t3 WHERE s < s
SELECT * FROM t1 WHERE (v - 8 <= -29) AND ((name IS NOT NULL) AND (v > 28))
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -39, 'n')
UPDATE t1 SET name = 'qrwj' WHERE 'u' || name <= 'hhbxj'
SELECT c, a + 6, n + 6 AS al2 FROM t2 WHERE c >= 'izgm'
DELETE FROM t3 WHERE ((s > s) AND (k + 9 < -46)) OR (k + 2 <> 22)
UPDATE t3 SET s = s || 'plxv' WHERE k >= k
SELECT * FROM t1 WHERE ((id + 2 > -32) OR (id <= 46)) OR ((v IS NULL) OR ('cxcsq' > 'qbvpe'))
INSERT INTO t1 (id, v, name) VALUES (0, 42, 'a'), (26, -50, 'xwtoa'), (30, -19, 'j')
SELECT * FROM t1
COMMIT
INSERT INTO t3 (k, s) VALUES (1, 'yo'), (23, 'zj'), (25, 'vtnra')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, -29, 'ri'), (8, 11, 'lt')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 19, 'yruhg'), (3, 4, -44, NULL), (6, 2, 2, 'basrd')
UPDATE t3 SET s = 'hke' WHERE (k + 3 >= 1) OR (NOT (s IS NULL))
INSERT INTO t3 (k, s) VALUES (13, NULL)
SELECT * FROM t1 WHERE 'ksxvj' || name = 'yxaz'
INSERT INTO t1 (id, v, name) VALUES (19, 11, 'sg'), (12, 40, 'n')
DELETE FROM t1 WHERE (28 = 25) OR (v IS NOT NULL)
UPDATE t3 SET s = s || 'nzxnr'
UPDATE t3 SET s = s || 't' WHERE ((k <= k) AND (s >= s)) OR (k < k)
COMMIT
UPDATE t1 SET name = name || 'dzya'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 35, 'j'), (0, 3, -46, 'b')
INSERT INTO t3 (k, s) VALUES (15, 'ywrn'), (24, 'fu'), (16, 'x')
COMMIT
INSERT INTO t3 (k) VALUES (13), (20), (17)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (10, 'qod'), (2, 'ncvz')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 27, NULL)
UPDATE t3 SET s = 'smrt' WHERE s <> s
UPDATE t1 SET name = name || 'pxpt', v = 49 WHERE id > -18
SELECT b, c, c FROM t2 WHERE n - 7 < -43
SELECT c, n + 1 AS al1 FROM t2 WHERE c > c
INSERT INTO t1 (id, v, name) VALUES (7, -15, 'wjem')
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1 WHERE name < name
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 35, 'ab'), (4, 0, 8, NULL), (3, 3, 15, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k AS al0, 36 FROM t3
INSERT INTO t1 (id, v, name) VALUES (28, -6, 'opkqi')
UPDATE t1 SET v = v + 7 WHERE (id * 3 <= 8) OR (name IS NULL)
SELECT id FROM t1 WHERE NOT (NOT (17 <= -22))
SELECT c FROM t2 WHERE (NOT (c >= c)) AND (b - 3 > -24)
COMMIT
BEGIN
UPDATE t1 SET name = 'ftctj', v = v % 7
UPDATE t3 SET s = s || 'ffoj' WHERE k >= 23
INSERT INTO t3 (k) VALUES (8)
SELECT a, b FROM t2
SELECT n + 3, a, n / -3 FROM t2 WHERE (n <= -36) OR ((a IS NULL) AND (c >= c))
UPDATE t1 SET name = name || 'jv' WHERE ((name <= name) AND (name IS NOT NULL)) OR ((name || 'w' <> 'xpd') AND (name IS NULL))
SELECT * FROM t3 WHERE 'zsyqw' > 'n'
COMMIT
BEGIN
SELECT * FROM t3 WHERE NOT (NOT (s IS NOT NULL))
UPDATE t1 SET v = v + 9 WHERE NOT (id <> -11)
SELECT s FROM t3 WHERE ((17 <= 11) OR ('k' || s >= 'iued')) AND (k IS NOT NULL)
SELECT * FROM t2 WHERE NOT ((-49 <> -36) OR ('dlhlj' <= 'vocp'))
DELETE FROM t3 WHERE s <> s
SELECT 19 AS al0, k % 3 AS al1, k / -3 AS al2 FROM t3
INSERT INTO t3 (k) VALUES (4), (16), (15)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1
SELECT s FROM t3 WHERE NOT ((k = k) AND (s <= s))
INSERT INTO t1 (id, v, name) VALUES (38, 28, 'ak')
DELETE FROM t2
INSERT INTO t3 (k) VALUES (26), (25)
UPDATE t3 SET s = 'gxzgo'
DELETE FROM t3 WHERE 'bjtn' <= 'vbbxs'
DELETE FROM t3 WHERE NOT (k >= k)
SELECT a AS al0, b FROM t2
UPDATE t1 SET name = name || 'ukn'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 37, 'ymh')
INSERT INTO t3 (k, s) VALUES (2, 'hj'), (4, 'xxfg')
INSERT INTO t3 (k, s) VALUES (29, 'zhc'), (14, 'crtq'), (9, 'cp')
SELECT name, name FROM t1 WHERE (name IS NULL) OR (NOT (v > 48))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (34, NULL, 'egxy'), (23, NULL, 'y')
SELECT -24 AS al0, v, name FROM t1 WHERE name >= 'bckom'
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 40, 'kmiau')
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 3, 'qiq'), (0, 0, -20, 'g')
UPDATE t2 SET c = c || 'fkt' WHERE ((b <= -24) AND (c >= c)) AND ((n IS NULL) AND (b - 1 > -32))
SELECT b FROM t2 WHERE NOT (c = 'zlvlp')
SELECT 3 AS al0, k, k FROM t3 WHERE NOT ((k = k) AND (s = 'lhffi'))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT s FROM t3 WHERE NOT (NOT (k IS NOT NULL))
UPDATE t3 SET s = s || 'lqqcl'
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -7, 'x'), (0, 0, -4, 'npen')
SELECT * FROM t3 WHERE NOT (k IS NULL)
INSERT INTO t3 (k) VALUES (18), (10)
SELECT n - 4 AS al0 FROM t2
DELETE FROM t1 WHERE (v > id) AND ((name = name) OR (name IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -17, 'bbo'), (1, 3, -46, 'pb'), (6, 6, -40, 'xj')
UPDATE t3 SET s = s || 'quvdu' WHERE k IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (15, 41, 'fadad')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -35, 'ul'), (0, 6, 1, 'n')
COMMIT
DELETE FROM t3 WHERE ((k < k) AND (s IS NULL)) AND (NOT (s < s))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'w'), (8, 4, 'o')
SELECT v FROM t1 WHERE ((name <> name) OR ('lhl' <= 'vkx')) OR ((name <> name) AND (name || 'x' = 'ikqn'))
INSERT INTO t1 (id, v, name) VALUES (26, -24, 'os'), (14, 17, 'rsi'), (11, -12, 'f')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v % 2 WHERE NOT (NOT (38 <= 24))
INSERT INTO t1 (id, v, name) VALUES (4, -22, 'n')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 30, 'rpcjd'), (6, 2, -25, 'mmap'), (4, 4, 11, 'gsblp')
SELECT name, v + 5 AS al1 FROM t1 WHERE name < name
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'o'), (0, 2, NULL, 'ti')
ROLLBACK
DELETE FROM t1 WHERE ((-35 < -42) AND (v <> -44)) OR (name IS NOT NULL)
BEGIN
UPDATE t3 SET s = s || 'gy' WHERE NOT (NOT (k > -23))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -14, NULL)
UPDATE t2 SET n = n % -3
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (5, 'jvmx'), (23, 'nzlg'), (15, 'haq')
UPDATE t1 SET v = v % -3, name = 'v' WHERE NOT (NOT (v IS NULL))
DELETE FROM t2 WHERE NOT ((b <= -21) AND (c <> c))
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
DELETE FROM t2 WHERE ((n IS NULL) AND (c > c)) AND (c <= 'sqsc')
DELETE FROM t2 WHERE c IS NOT NULL
SELECT -6 AS al0, s FROM t3 WHERE (k < k) OR (k <= k)
SELECT k - 9, k AS al1 FROM t3 WHERE k % -3 > -50
SELECT * FROM t1 WHERE NOT ((name >= name) AND (name || 'dav' >= 'yyr'))
COMMIT
DELETE FROM t1
BEGIN
UPDATE t2 SET c = c || 's' WHERE ('mrvau' < 'kgpsc') AND (c >= c)
SELECT n - 7 AS al0, c, b FROM t2
SELECT name, id - 3 AS al1, id FROM t1 WHERE v < 12
SELECT a % 2 AS al0, n - 5 AS al1, 30 AS al2 FROM t2
DELETE FROM t2 WHERE c IS NULL
INSERT INTO t3 (k, s) VALUES (0, 'djqo'), (15, NULL)
DELETE FROM t3 WHERE s >= s
SELECT * FROM t1
COMMIT
BEGIN
SELECT c, c FROM t2
SELECT k, k + 1 AS al1, k + 3 AS al2 FROM t3 WHERE s > s
SELECT a AS al0, b, n AS al2 FROM t2 WHERE (a IS NULL) OR ((23 > -17) OR (a < -21))
UPDATE t3 SET s = 'uuhv' WHERE NOT ((k + 3 < -4) AND (k <> k))
SELECT k + 4 AS al0, k FROM t3
SELECT v, name FROM t1 WHERE (('b' <> 'ckt') AND (name = name)) OR ((name || 'rrk' >= 'qx') OR (v IS NOT NULL))
UPDATE t1 SET name = 'bw', v = v % 7 WHERE ((id * 2 <= -37) AND (name IS NULL)) OR ((v IS NULL) OR (v <= 27))
UPDATE t3 SET s = s || 'krj'
COMMIT
BEGIN
UPDATE t1 SET name = name || 'whho', v = v - 6 WHERE name IS NULL
SELECT v FROM t1
INSERT INTO t3 (k) VALUES (1), (19)
UPDATE t3 SET s = s || 'dq' WHERE k + 9 < 33
UPDATE t1 SET name = name || 'jklrz' WHERE ((v - 3 < 18) OR (name IS NOT NULL)) AND ((v >= v) AND (name = name))
DELETE FROM t2 WHERE c IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -45, 'uwxcl')
DELETE FROM t3
UPDATE t1 SET name = name || 'xrg'
DELETE FROM t3
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t2 WHERE (a = n) OR ((b = b) OR (c < c))
COMMIT
BEGIN
DROP TABLE IF EXISTS t2
UPDATE t2 SET n = n - 3 WHERE n <> 13
SELECT a / -3, n / 2 AS al1 FROM t2 WHERE c <= 'kmh'
DELETE FROM t2
UPDATE t1 SET v = v + 9, name = NULL WHERE (NOT (v <= v)) AND (name IS NULL)
UPDATE t1 SET name = name || 'proi', v = v - 8 WHERE NOT (name < name)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -38, 'vkxr')
SELECT c FROM t2 WHERE NOT (n IS NULL)
COMMIT
BEGIN
SELECT id + 2 AS al0, v AS al1 FROM t1
SELECT k + 7 AS al0, k FROM t3
COMMIT
INSERT INTO t3 (k, s) VALUES (22, 'k'), (2, 'axfw'), (5, 'm')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v % 3
INSERT INTO t3 (k, s) VALUES (16, 'yaj')
UPDATE t3 SET s = 'mdd' WHERE ((s IS NULL) AND (s < s)) OR ((k + 3 = -15) OR (k * 2 <> -8))
INSERT INTO t3 (k, s) VALUES (12, 'rrsnz')
UPDATE t2 SET n = n + 4 WHERE c <> c
SELECT * FROM t2
SELECT -17 AS al0 FROM t1 WHERE v - 4 > 39
COMMIT
BEGIN
DELETE FROM t1 WHERE (v < v) AND (NOT (v <> -22))
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, NULL, 'gic')
SELECT * FROM t3 WHERE s <> s
DELETE FROM t3 WHERE (s || 'oce' < 'nqn') OR ((s >= s) OR (k <= k))
INSERT INTO t3 (k, s) VALUES (27, 'lkoh')
SELECT k - 7, s FROM t3
INSERT INTO t3 (k, s) VALUES (14, 'dje'), (11, 'pl'), (1, 'f')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DROP TABLE t3
UPDATE t1 SET v = v % 7 WHERE NOT ((id > 13) AND (name <> 'bhmw'))
DELETE FROM t2
DELETE FROM t3 WHERE NOT (s || 'xmxmi' <= 'oia')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, 49, 'af'), (1, 6, NULL)
SELECT * FROM t3
SELECT -42 AS al0 FROM t3 WHERE k < k
DELETE FROM t1 WHERE ('wlvcn' <> 'm') OR (v IS NOT NULL)
UPDATE t2 SET n = n - 4, c = c || 'aktnr'
COMMIT
INSERT INTO t3 (k, s) VALUES (12, 'qhv'), (15, 'gpvdy'), (29, 'ycj')
BEGIN
SELECT b AS al0, n AS al1 FROM t2
SELECT k % 7 AS al0 FROM t3 WHERE NOT (k - 3 > -17)
UPDATE t3 SET s = 'z' WHERE s <= s
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 21, 'shrka'), (6, 4, -27, NULL)
INSERT INTO t3 (k) VALUES (9)
UPDATE t3 SET s = 'dalim'
INSERT INTO t1 (id, v, name) VALUES (23, -30, NULL)
INSERT INTO t1 (id, v, name) VALUES (38, -19, 'e'), (8, -45, 'x')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -13, 'e')
DELETE FROM t1 WHERE name <> name
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -37, 'tvup'), (3, 0, NULL, 'xf')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, 2, 'e'), (24, 34, 'i'), (23, -35, 'dzn')
DELETE FROM t1 WHERE name < 'mdbb'
SELECT * FROM t3 WHERE (k + 1 < -45) AND (k > k)
DELETE FROM t3 WHERE k - 1 >= -17
DELETE FROM t2 WHERE (NOT (n + 8 <= -11)) OR ((c >= c) OR (c IS NOT NULL))
UPDATE t3 SET s = s || 's'
UPDATE t2 SET c = 'dt' WHERE (b <> 17) OR (NOT (c IS NULL))
INSERT INTO t3 (k) VALUES (21)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET c = c || 'f', n = n - 5 WHERE NOT (NOT ('rj' || c < 'tyqdc'))
SELECT b + 3, n FROM t2 WHERE 'kvt' || c <= 'fw'
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'k'), (24, 'z'), (16, 'nnq')
UPDATE t2 SET n = n % 7, c = 'nys' WHERE a IS NULL
SELECT b, n, c FROM t2
INSERT INTO t1 (id, v, name) VALUES (19, -12, 'q'), (37, NULL, 'wg')
INSERT INTO t3 (k, s) VALUES (17, 'vwzw'), (24, 'trb'), (4, 'cw')
UPDATE t2 SET n = -36
SELECT b, c, c FROM t2 WHERE c IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT n / 2 FROM t2 WHERE c || 'dhc' >= 'ryjw'
UPDATE t3 SET s = s || 'r' WHERE ((k IS NOT NULL) AND ('vy' || s < 'zn')) AND (('wo' || s <> 'qu') OR (k IS NULL))
DELETE FROM t2 WHERE ((a = b) OR (n - 2 <= 47)) AND (('pjqz' || c > 'apdmz') OR (n - 9 <> 28))
COMMIT
INSERT INTO t3 (k, s) VALUES (15, 'slcrb'), (5, 'xd'), (18, 'bn')
BEGIN
SELECT k + 7, k FROM t3 WHERE NOT ((k IS NOT NULL) AND (16 <= -23))
SELECT * FROM t2
SELECT * FROM t1 WHERE NOT ('eol' <> 'wvjzw')
INSERT INTO t3 (k, s) VALUES (9, 'lmqb')
SELECT k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 34, 'jh')
UPDATE t2 SET n = n % 7, c = c || 'iwvu' WHERE n = 47
DELETE FROM t2 WHERE 'whzfn' || c > 'rrras'
SELECT v % -3, id AS al1 FROM t1 WHERE id - 3 < 44
INSERT INTO t3 (k) VALUES (18), (9)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 23, NULL)
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'jnsd', v = -23
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 6, NULL), (0, 2, -48, 'dkq')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 50, NULL), (4, 2, -44, 'xnpsm')
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'kqzff'), (40, 8, 'r')
INSERT INTO t3 (k, s) VALUES (26, 'kou')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t3 SET s = s || 'iek' WHERE ((-31 = 19) AND (k * 3 = 9)) AND ('ok' < 'u')
SELECT * FROM t2 WHERE a - 4 <> -23
DELETE FROM t3 WHERE (s || 'mguh' >= 'gkoc') OR ((k < k) OR (k + 8 = 49))
SELECT k, k AS al1, s FROM t3 WHERE s <> s
INSERT INTO t1 (id, v, name) VALUES (-5, -6, 'tthac')
SELECT * FROM t1 WHERE id + 1 >= -30
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 43, NULL), (0, 5, 17, 'drh'), (0, 5, 29, NULL)
BEGIN
INSERT INTO t3 (k) VALUES (19), (7), (11)
SELECT * FROM t2
INSERT INTO t3 (k) VALUES (19), (6), (13)
SELECT id, name, name FROM t1 WHERE NOT (NOT (name || 'v' > 'oh'))
UPDATE t1 SET name = name || 'ryzok', v = -36 WHERE v <= v
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE ((-21 >= -38) AND (id <> id)) OR (NOT (v IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (14, 'u'), (0, 'x'), (25, NULL)
DELETE FROM t2 WHERE ((c = c) AND (c <= c)) OR (c > c)
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, NULL, 'xjum'), (3, 5, -24, 'l'), (4, 1, -44, NULL)
SELECT k AS al0, k AS al1 FROM t3 WHERE k <= k
COMMIT
BEGIN
SELECT * FROM t2 WHERE NOT (c >= c)
SELECT c FROM t2
SELECT * FROM t1 WHERE id <= id
SELECT k FROM t3
COMMIT
UPDATE t3 SET s = s || 'cqnik'
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'wsfxl'), (13, 'eezav')
SELECT n, a - 7 FROM t2 WHERE NOT (NOT (a = n))
INSERT INTO t3 (k, s) VALUES (25, 'i'), (10, 'i')
UPDATE t3 SET s = s || 'oe' WHERE k + 7 <= -41
INSERT INTO t1 (id, v, name) VALUES (37, -40, 'm'), (16, 2, NULL)
SELECT v, id FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2
UPDATE t3 SET s = 'mi'
SELECT * FROM t2 WHERE NOT (c > c)
INSERT INTO t1 (id, v, name) VALUES (26, -14, 'au'), (17, -46, 'asesk'), (26, 22, 'lt')
UPDATE t3 SET s = 'uzx' WHERE (s IS NULL) AND (NOT (k + 9 <= 29))
SELECT a FROM t2
UPDATE t1 SET name = NULL WHERE v >= v
SELECT k - 4 FROM t3 WHERE k % 3 <> 34
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET name = 't' WHERE name IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -26, 'd'), (2, 5, 20, NULL)
ROLLBACK
BEGIN
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 30, 'w'), (6, 3, -45, 'jaqjt')
SELECT v - 6 AS al0, name, name FROM t1 WHERE NOT (name >= 'zj')
SELECT k FROM t3 WHERE k - 5 <= -33
DROP TABLE t1
COMMIT
SELECT a + 1 AS al0, n, c FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id AS al0, id, v % -3 AS al2 FROM t1 WHERE name || 'wkyk' = 'v'
INSERT INTO t1 (id, v, name) VALUES (8, 43, 'kzlnf'), (12, -37, 'x'), (32, 25, 'sqka')
COMMIT
BEGIN
DELETE FROM t1 WHERE NOT ((v % 2 <> 32) AND ('ir' = 'ukhs'))
SELECT id, id FROM t1 WHERE name < name
UPDATE t3 SET s = 'isw' WHERE k = k
INSERT INTO t1 (id, v, name) VALUES (5, 40, NULL), (11, -25, NULL), (5, 24, 'ice')
SELECT v AS al0, name, v - 1 FROM t1
DELETE FROM t1 WHERE NOT ((v < -38) AND (id % 7 <> -34))
SELECT k + 3 AS al0, s FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -28, 'b'), (4, 4, -14, 'i'), (4, 1, 23, 'arflw')
DELETE FROM t2 WHERE b + 3 >= 13
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'comqi')
UPDATE t1 SET v = v % 2 WHERE NOT (NOT (id < id))
DELETE FROM t3 WHERE (('ucal' <= 'pi') OR (s = s)) OR (k - 4 = -36)
INSERT INTO t1 (id, v, name) VALUES (6, NULL, NULL), (0, -45, NULL)
SELECT c, n / 7 AS al1, b FROM t2 WHERE b > a
INSERT INTO t1 (id, v, name) VALUES (33, -17, 'vwk'), (-2, NULL, NULL), (9, -44, NULL)
DELETE FROM t1 WHERE 'dwe' || name >= 'eblkz'
SELECT * FROM t3 WHERE NOT (NOT (k * 2 < -23))
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -14, 'czecp')
DELETE FROM t2 WHERE 'kbagv' || c < 'nro'
SELECT * FROM t1 WHERE 'cu' || name <= 'ujq'
UPDATE t3 SET s = 'f' WHERE k <> k
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, NULL, 'ixe')
UPDATE t2 SET c = 'xregs', n = n % -3 WHERE n + 6 > 28
DROP TABLE IF EXISTS t3
UPDATE t1 SET v = v - 9 WHERE v IS NOT NULL
DROP TABLE IF EXISTS t1
SELECT a, a FROM t2
SELECT k AS al0, k, k - 4 FROM t3 WHERE k <> k
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'vkhe' WHERE ('zo' || s <> 'cg') AND ((k - 9 <= -27) AND (k >= k))
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -12, 'dnwzp'), (4, 5, -40, NULL)
SELECT id FROM t1
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t2
UPDATE t1 SET name = 'glz', v = v + 7 WHERE id >= 1
UPDATE t2 SET c = c || 'rbcv' WHERE b IS NULL
SELECT n AS al0, c FROM t2 WHERE ((c IS NULL) OR (b > n)) AND (NOT ('t' = 'xap'))
UPDATE t3 SET s = 'hqpuu'
SELECT a - 4, a % 7 FROM t2 WHERE (b = 31) OR ('tnni' || c <> 'xyqb')
INSERT INTO t1 (id, v, name) VALUES (26, -29, NULL), (-3, 4, 'o')
SELECT v FROM t1 WHERE (name <= name) OR (id IS NULL)
SELECT * FROM t1
UPDATE t2 SET n = n - 3, c = c || 'yj'
UPDATE t1 SET name = 'jwh', v = v % -3 WHERE id < 37
COMMIT
BEGIN
SELECT k, s FROM t3 WHERE ((k <> 10) OR (k * 2 <= -6)) OR (-44 = 20)
SELECT n, a FROM t2 WHERE c || 'ra' > 'eo'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT c, c FROM t2
INSERT INTO t3 (k, s) VALUES (23, 'yj'), (3, 'c')
COMMIT
BEGIN
UPDATE t3 SET s = s || 'hcot'
SELECT a + 3, 22 FROM t2 WHERE 'b' || c < 'n'
SELECT id FROM t1 WHERE name IS NULL
UPDATE t2 SET c = c || 'h', n = n % 3 WHERE (NOT (n <= b)) AND (NOT (c IS NOT NULL))
UPDATE t2 SET c = 'saza', n = n % 7 WHERE 'mvkik' < 'zfc'
SELECT * FROM t2
SELECT c, b FROM t2 WHERE (c >= c) AND ((a <> a) OR (n < -5))
SELECT 6, id AS al1 FROM t1 WHERE (NOT (name || 'jd' < 'fur')) AND (name || 'brxxu' >= 'pnpuz')
DELETE FROM t1 WHERE ((v <> 48) OR (v < id)) AND (NOT (v >= v))
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (0, NULL)
UPDATE t1 SET v = v - 5 WHERE ((id > v) AND (v <= 13)) OR ((v > id) OR (v = v))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 5, 'o')
UPDATE t3 SET s = 'miv' WHERE s > s
SELECT * FROM t2 WHERE n + 7 <= 35
SELECT c, c, n FROM t2 WHERE (c > c) OR ((n * 3 > -25) AND (c IS NULL))
COMMIT
BEGIN
SELECT v, -29, id FROM t1 WHERE v <= 41
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, NULL, 'rvaub'), (0, 4, -5, 'eh'), (6, 0, NULL, 'or')
INSERT INTO t3 (k, s) VALUES (12, 'fk')
SELECT k % 7, k, k FROM t3 WHERE 'e' > 'craw'
INSERT INTO t3 (k, s) VALUES (18, 'mxx')
INSERT INTO t1 (id, v, name) VALUES (34, 13, 'g'), (12, 26, 'bbkzm'), (39, -45, 'fzvlj')
UPDATE t3 SET s = 'sps' WHERE NOT (k <= 19)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (6)
SELECT 25 AS al0, k AS al1, 22 FROM t3 WHERE NOT (NOT (s IS NULL))
INSERT INTO t3 (k, s) VALUES (14, 'wxbcp'), (25, 'dehan')
SELECT id, id, v FROM t1 WHERE name <> 'gtvf'
INSERT INTO t3 (k, s) VALUES (20, NULL), (28, 'vfx'), (30, 'zyuqp')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT k, k - 1 AS al1, k % 7 AS al2 FROM t3 WHERE (k < k) AND (k > k)
SELECT b + 3, c, a FROM t2 WHERE (b - 1 <> -29) OR (NOT ('jakn' <> 'g'))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -10, 'mwny'), (2, 4, -35, 'otz'), (6, 5, 14, 'kmx')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, -35, NULL)
INSERT INTO t3 (k, s) VALUES (11, 'yiap')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -30, 'tj'), (1, 0, 6, NULL), (5, 4, 44, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 5, 'vzp')
INSERT INTO t1 (id, v, name) VALUES (2, 31, 'ujcl'), (37, 50, 'pkw'), (18, -50, 'no')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n + 7 FROM t2
SELECT n / 2, b AS al1, c FROM t2
SELECT k % 2 AS al0, s FROM t3 WHERE s < s
SELECT * FROM t3
SELECT * FROM t1
INSERT INTO t3 (k) VALUES (6), (4), (15)
UPDATE t2 SET c = 'asab', n = -39 WHERE b IS NOT NULL
DROP TABLE t2
UPDATE t3 SET s = s || 'ysqo' WHERE k > -49
DELETE FROM t1
INSERT INTO t3 (k) VALUES (6), (13), (27)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 7, name = name || 'qgct'
INSERT INTO t3 (k, s) VALUES (8, 'tkpx'), (1, 'emb'), (4, NULL)
SELECT b + 5 AS al0 FROM t2
INSERT INTO t3 (k) VALUES (21), (24), (7)
DELETE FROM t3 WHERE (k % 2 <= 4) AND ((k <> k) OR ('efz' >= 'gvn'))
INSERT INTO t3 (k, s) VALUES (16, 'idtk'), (26, 'llgdm'), (18, 'wzdj')
INSERT INTO t3 (k, s) VALUES (29, 'xwrz'), (17, NULL), (14, 'peeus')
DELETE FROM t2 WHERE ((a % -3 <> -40) OR (b <> a)) OR (NOT (c IS NOT NULL))
UPDATE t3 SET s = 'yhy'
COMMIT
BEGIN
SELECT k AS al0 FROM t3 WHERE s IS NOT NULL
INSERT INTO t3 (k, s) VALUES (12, 'mjw'), (8, 'iccw'), (21, 'jnsf')
SELECT k AS al0, s, k FROM t3 WHERE (k >= 35) AND (s > 'u')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, 'pueus'), (6, 0, -43, 'plsd'), (1, 2, 1, 't')
INSERT INTO t3 (k, s) VALUES (11, 'vgpzc')
SELECT k AS al0, k + 5 AS al1 FROM t3
INSERT INTO t1 (id, v, name) VALUES (19, 7, 'g')
SELECT * FROM t3 WHERE NOT (s = s)
SELECT * FROM t1 WHERE id < -4
SELECT k, k FROM t3 WHERE ((k <> k) AND (k >= k)) AND ((k <> -10) AND (27 = 26))
UPDATE t2 SET n = n - 2, c = 'llpa' WHERE (n IS NOT NULL) OR (NOT (a < n))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE ((id + 8 <= 5) OR (v > id)) AND (NOT (name IS NULL))
INSERT INTO t3 (k, s) VALUES (12, 'jzmxk')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 40, NULL), (1, 3, 20, 'biw')
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 34, NULL), (2, 0, -4, 'fgyen'), (1, 3, NULL, 'y')
SELECT * FROM t3 WHERE 'ztl' <= 'awsu'
DELETE FROM t2 WHERE c >= c
INSERT INTO t3 (k, s) VALUES (12, 'qi'), (5, 'wd'), (7, 'j')
UPDATE t3 SET s = 'ulxtk' WHERE s IS NOT NULL
UPDATE t3 SET s = s || 'vbukq' WHERE ((s < 'l') OR (k IS NOT NULL)) OR ((k < k) OR (k < k))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'ns' WHERE ((k IS NULL) OR (s IS NULL)) AND (k % -3 <> -37)
SELECT v, v / 3 AS al1 FROM t1 WHERE v > 20
UPDATE t1 SET v = v - 1, name = 'pedcs' WHERE ((id < v) OR (v > v)) OR (NOT (name < name))
SELECT * FROM t1 WHERE v <= 6
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, NULL, 'iqbil'), (3, 6, -45, NULL), (5, 4, 32, 'ev')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-5, NULL, 'eep'), (12, NULL, 'l')
DROP TABLE IF EXISTS t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 19, 'ipf')
INSERT INTO t1 (id, v, name) VALUES (39, NULL, 'f'), (32, NULL, 'lswn')
INSERT INTO t1 (id, v, name) VALUES (3, 39, 'n')
INSERT INTO t3 (k) VALUES (23), (15)
DELETE FROM t2 WHERE ((c IS NOT NULL) AND (a + 2 = 43)) OR ('qevso' || c < 'w')
INSERT INTO t1 (id, v, name) VALUES (10, -42, 'pvsnz'), (8, NULL, 'clgjf'), (-3, NULL, 'wt')
DELETE FROM t2 WHERE c IS NULL
INSERT INTO t3 (k, s) VALUES (0, 'm')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -2, 'frzqz'), (2, 4, 3, NULL)
UPDATE t3 SET s = s || 'k'
INSERT INTO t1 (id, v, name) VALUES (13, 27, 'y')
DELETE FROM t2 WHERE c IS NULL
SELECT id FROM t1 WHERE (NOT (id + 2 = -40)) AND ((name IS NOT NULL) OR (v <= id))
SELECT c, a, n FROM t2 WHERE (a + 8 > 9) AND (a >= -11)
UPDATE t3 SET s = 'qxup' WHERE k > k
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, NULL, NULL), (7, -50, 'hklx')
SELECT k % 3 FROM t3 WHERE k + 1 < 14
UPDATE t1 SET name = name || 'nueye', v = v % 7 WHERE -46 = -3
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'gg')
UPDATE t2 SET n = -50, c = 'qeb'
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -20, 'dm'), (4, 6, 38, 'ewf')
INSERT INTO t3 (k, s) VALUES (3, 'd'), (18, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -37, 'rewxj')
UPDATE t1 SET name = name || 'b'
UPDATE t1 SET name = 'x' WHERE id < -29
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DROP TABLE IF EXISTS t2
UPDATE t2 SET c = 'ichxs', n = n + 5 WHERE b <= 6
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 14, 'axob'), (6, 2, NULL, 'kypv')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (34, -49, 'uai'), (12, -6, 'n')
SELECT k % 3 AS al0, s FROM t3 WHERE NOT (k + 6 <= -42)
SELECT * FROM t2 WHERE (c || 'dsypg' <= 'omypc') AND ((n + 4 <> -44) AND (n IS NOT NULL))
SELECT * FROM t3
SELECT name, v, name FROM t1 WHERE v + 8 <= -22
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 49, 'vog'), (2, 6, -38, 'lbfmd')
ROLLBACK
BEGIN
SELECT id / 3, id FROM t1 WHERE NOT ('txe' <= 'yjvd')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'cjdsw')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b + 2, n - 3 AS al1, c FROM t2 WHERE c >= c
SELECT b FROM t2 WHERE (c || 'kjbfs' <> 'boy') OR (c = 'slyr')
INSERT INTO t1 (id, v, name) VALUES (39, 40, 'g'), (26, -5, NULL)
SELECT * FROM t3 WHERE (k >= k) OR ((k IS NULL) OR (k = -2))
INSERT INTO t3 (k, s) VALUES (15, 'y')
UPDATE t1 SET v = -32 WHERE NOT (id = 25)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -44, 'ld')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (16, 'popk'), (12, NULL)
UPDATE t3 SET s = 'f' WHERE (s IS NULL) OR (NOT ('owldw' || s <= 'web'))
UPDATE t2 SET n = n % 7 WHERE 'd' || c < 'diam'
DELETE FROM t1 WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (31, 4, 'ygii'), (35, 43, 'vejj')
UPDATE t1 SET name = 'knp' WHERE NOT (NOT (v < id))
INSERT INTO t3 (k) VALUES (10), (14)
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -25, 'wn'), (0, 6, 44, 'lsd'), (1, 5, NULL, 'jj')
DELETE FROM t3
SELECT * FROM t1 WHERE (id = 49) AND ((id * 3 <= -28) OR (id >= id))
COMMIT
BEGIN
SELECT n, c FROM t2 WHERE ((n - 9 = 48) OR (a = n)) OR ((c < c) AND (c IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (-3, 2, 'sgcm'), (11, 8, 'ay')
SELECT k FROM t3
SELECT * FROM t1 WHERE ((id <= 12) AND (id <= v)) AND (id < v)
UPDATE t3 SET s = 'o' WHERE s = s
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 35, 'gxbra')
INSERT INTO t3 (k, s) VALUES (24, 'kykng'), (16, 'y'), (2, 'cgwgi')
SELECT * FROM t1
COMMIT
SELECT * FROM t3 WHERE k + 6 > -10
DELETE FROM t2 WHERE b < 37
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'ioc' WHERE NOT (s < s)
INSERT INTO t3 (k, s) VALUES (10, 'tyocp')
INSERT INTO t3 (k, s) VALUES (20, 'bwmhk')
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 12, 'xwnq')
UPDATE t2 SET n = n - 6, c = 'z' WHERE c IS NULL
UPDATE t2 SET c = 'x', n = n % 7 WHERE ((n % 2 >= -23) AND (b + 8 > -43)) AND (NOT (a IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (20, 'ptmsq'), (2, 'nag')
UPDATE t2 SET n = n % 2 WHERE c || 'ov' >= 'ylyq'
UPDATE t1 SET name = 'wdp' WHERE v >= -40
UPDATE t1 SET name = name || 'o', v = v - 2
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (16), (23), (21)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET v = v % 7 WHERE name < 'gnt'
SELECT k, k FROM t3 WHERE NOT ((k <= 43) AND (35 > 14))
INSERT INTO t1 (id, v, name) VALUES (-2, -11, 'qtqzi'), (1, 39, 'ii')
INSERT INTO t1 (id, v, name) VALUES (3, 21, NULL), (37, -50, 'xoy')
UPDATE t1 SET v = v - 6, name = name || 'sj' WHERE name <> name
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (1, 30, 'diciq'), (37, 27, 'td')
DELETE FROM t1 WHERE id - 1 >= -9
SELECT v FROM t1 WHERE id % 7 < 33
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 16, 'dhnfd'), (1, 1, 39, 'dt'), (3, 0, NULL, 'm')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 10, 'ok'), (6, 5, -36, 'drzo'), (3, 6, 16, 'uw')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 2, 'ovrf'), (3, 4, 47, 'z')
SELECT name, 28, v FROM t1 WHERE v >= id
SELECT v, v, v FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 42, 'uwr')
INSERT INTO t1 (id, v, name) VALUES (12, -39, 'hacgj'), (27, 3, 'nyqhf')
INSERT INTO t3 (k, s) VALUES (5, 'ecqf')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
DELETE FROM t3 WHERE ((30 <> 34) OR (k < k)) OR ((k = k) AND ('ahe' < 'zpzdz'))
BEGIN
INSERT INTO t3 (k, s) VALUES (0, 'g'), (6, 'ygbkv')
SELECT name FROM t1 WHERE id <= -20
UPDATE t1 SET v = v + 6 WHERE (NOT (name || 'sicaq' <> 'azei')) AND (id = v)
UPDATE t3 SET s = s || 'y' WHERE (NOT (s > s)) OR ('uetw' || s >= 'or')
UPDATE t2 SET n = n % 2 WHERE a = 6
UPDATE t1 SET name = name || 'dc', v = v - 8 WHERE id <= id
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, NULL, 'vjlsx')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t1 WHERE NOT (NOT (v % 3 < 7))
UPDATE t3 SET s = s || 'yld' WHERE k = k
SELECT k % 7 AS al0, k FROM t3 WHERE (NOT (k + 2 <> -19)) OR (k >= k)
UPDATE t3 SET s = s || 'jbsd' WHERE ((k % 3 <> 14) OR (s = s)) OR (-46 >= 49)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k, k FROM t3 WHERE (NOT (k - 7 >= 47)) AND (s >= 'na')
INSERT INTO t3 (k) VALUES (14)
INSERT INTO t1 (id, v, name) VALUES (2, -3, 'e'), (-4, 23, 't')
DELETE FROM t3
ROLLBACK
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t2 WHERE ((n >= n) OR (n % 3 <= -26)) OR ('iav' || c >= 'wbqjz')
DELETE FROM t3 WHERE (k <= -10) OR (NOT (s > s))
SELECT s FROM t3 WHERE (k < k) OR (k IS NOT NULL)
UPDATE t3 SET s = s || 'tbvfi' WHERE k - 3 < 23
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 16, NULL), (0, 5, -47, 'iyjes')
INSERT INTO t3 (k, s) VALUES (11, 'a')
COMMIT
BEGIN
SELECT k, k, k FROM t3 WHERE k <> k
SELECT -12 AS al0, s FROM t3 WHERE -26 <> -25
SELECT * FROM t1 WHERE ((id > id) AND (id < -11)) AND ((id = -6) OR (name IS NOT NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t2 WHERE c <> c
DELETE FROM t2
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (27, 42, 'df'), (27, -10, 'ivtw')
DELETE FROM t2 WHERE NOT (b < 8)
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 7, 'dfp'), (0, 0, -48, 'aqtpg')
DELETE FROM t2
UPDATE t1 SET name = name || 'eov'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b + 6 AS al0, a FROM t2
SELECT k + 5, k FROM t3 WHERE k + 3 >= -47
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, NULL, 'oed'), (1, 0, -9, 'zpgq')
INSERT INTO t1 (id, v, name) VALUES (16, 34, 'zqh')
SELECT * FROM t2
SELECT name, id FROM t1 WHERE (v IS NULL) AND ((name < name) OR (name IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (1, 'wtgs'), (18, 'cs')
UPDATE t1 SET v = v - 9, name = name || 'exw' WHERE NOT (id * 2 = -47)
INSERT INTO t3 (k, s) VALUES (9, 'vwj'), (10, 'xlbvh')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3 WHERE NOT (k = k)
DELETE FROM t1 WHERE NOT (id <> -25)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id, 19 AS al1 FROM t1 WHERE name > name
SELECT b, n + 5, b % 7 AS al2 FROM t2 WHERE NOT (b + 4 > 26)
UPDATE t3 SET s = 'sb'
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 13, 'giu'), (0, 0, 10, NULL), (2, 3, 24, 'ugja')
SELECT v FROM t1 WHERE id IS NOT NULL
UPDATE t3 SET s = 'cl'
SELECT k FROM t3 WHERE NOT (k > k)
UPDATE t3 SET s = s || 'tqovo' WHERE k < k
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 7, NULL), (6, 2, 7, 'xw')
UPDATE t2 SET c = c || 'if', n = n - 4 WHERE (c = c) OR (c IS NULL)
SELECT v + 7 AS al0, id - 2 AS al1, id FROM t1 WHERE v < v
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE 'oz' = 'q'
INSERT INTO t3 (k, s) VALUES (18, 'c'), (13, 'gbeub'), (0, 'u')
SELECT k AS al0 FROM t3 WHERE (k + 9 > 38) OR (s || 'naqzb' <> 'inp')
INSERT INTO t3 (k, s) VALUES (22, 'a'), (21, 'gkvor')
INSERT INTO t1 (id, v, name) VALUES (0, 7, 'v')
COMMIT
BEGIN
UPDATE t1 SET name = 'yyrqg'
SELECT * FROM t2 WHERE a > a
SELECT * FROM t2 WHERE (n % 3 >= 35) AND (-25 >= 50)
INSERT INTO t3 (k) VALUES (11)
INSERT INTO t1 (id, v, name) VALUES (25, NULL, 'hl'), (15, -19, NULL), (8, 39, 'wiaf')
SELECT n FROM t2 WHERE (b - 1 = 47) AND ((c IS NOT NULL) OR (n IS NULL))
SELECT -29, c FROM t2
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -41, 'iwdxk'), (5, 6, 42, 'qqa'), (6, 3, -7, NULL)
SELECT * FROM t3 WHERE NOT (s <= s)
UPDATE t3 SET s = 'itxgg' WHERE (s < 'qpdu') OR ('wet' || s = 'vj')
SELECT * FROM t1 WHERE ((id % 3 <= -50) OR (v <> id)) OR (v IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 5, 'kt'), (0, 6, 13, 'bfuo'), (4, 5, -38, 'aiwmn')
UPDATE t1 SET name = 'lvtif', v = v - 7 WHERE NOT (id IS NOT NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'nhwl' WHERE s IS NULL
SELECT n / 3 AS al0 FROM t2 WHERE NOT (a IS NULL)
DROP TABLE t2
INSERT INTO t3 (k) VALUES (30)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT a, c FROM t2 WHERE NOT ((a <> n) AND (a = b))
INSERT INTO t3 (k, s) VALUES (8, 'mbnza'), (2, 'r'), (26, 'wjxti')
UPDATE t3 SET s = s || 'crlyk'
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (15, 'hi'), (1, 'wo'), (18, 'qpeei')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 31, 'fxu'), (1, 5, 40, 'bjg')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 11, 'xua'), (5, 5, 0, 'vdzql'), (3, 4, 33, 'aevkb')
UPDATE t2 SET c = 'g' WHERE n = b
SELECT k AS al0, k + 4 AS al1, k FROM t3 WHERE (s < s) OR ((k - 2 >= 21) OR (s || 'pydeh' <= 'l'))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE NOT (k + 2 <= 39)
SELECT k FROM t3 WHERE NOT ((k = 3) AND (k >= -12))
INSERT INTO t3 (k) VALUES (28), (19), (1)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'p')
SELECT * FROM t2
SELECT * FROM t1 WHERE ((v IS NULL) AND (name >= name)) OR (NOT (name IS NULL))
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'bvesy' WHERE ((k IS NULL) OR ('mwl' || s > 'rs')) AND ((s > 'bwatv') OR (k % 3 <= 24))
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 50, 'r')
UPDATE t3 SET s = 'ulgcv' WHERE NOT (k <= k)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (19, 'v')
DELETE FROM t3 WHERE (NOT (s <> s)) AND ((s <= 'iynsx') OR (-1 > 31))
INSERT INTO t1 (id, v, name) VALUES (-3, 5, 'ljvc')
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -22, 'wz'), (2, 3, -44, NULL), (3, 5, -25, 'mmwpc')
ROLLBACK
INSERT INTO t3 (k, s) VALUES (16, 'zglr'), (30, NULL), (8, NULL)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, -40, 'qz')
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT n - 6, c, c FROM t2 WHERE b * 2 = 48
SELECT v, v AS al1 FROM t1 WHERE ('jtxza' <= 'nmorm') OR (name = 'zql')
UPDATE t2 SET n = n + 8 WHERE (c <> c) OR ((-5 <= 16) OR (c IS NOT NULL))
SELECT 39 AS al0, v, name FROM t1 WHERE name <= name
SELECT * FROM t3
UPDATE t1 SET v = v % 2, name = 'tb'
DELETE FROM t3 WHERE k <= k
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT a - 4 FROM t2 WHERE NOT (c <> c)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, -20, 'aydw')
BEGIN
SELECT b AS al0 FROM t2 WHERE (NOT (n <> -49)) AND (NOT (b >= 13))
DELETE FROM t3 WHERE (NOT (k > k)) OR ((k IS NULL) OR (k - 1 >= -2))
UPDATE t1 SET v = v % 2 WHERE (NOT ('c' <> 'nee')) OR (NOT (v <> 19))
SELECT id, v, -46 FROM t1 WHERE NOT (NOT (id = id))
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 21, 'agsup')
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT v, id, name FROM t1 WHERE id <= v
DELETE FROM t1 WHERE name = name
UPDATE t1 SET name = name || 'u' WHERE name >= name
COMMIT
BEGIN
UPDATE t3 SET s = 'sdkz' WHERE k IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, NULL, 'cgier')
UPDATE t2 SET n = n + 6, c = c || 'vgwg'
SELECT * FROM t2 WHERE c || 'tox' >= 'tb'
SELECT c, n / 2 AS al1 FROM t2 WHERE NOT (NOT (b < n))
SELECT v + 8, v FROM t1 WHERE NOT (v >= 10)
DELETE FROM t2 WHERE n + 9 <= -24
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t3 WHERE ((k <> k) OR (s <= s)) OR (k > k)
ROLLBACK
BEGIN
UPDATE t1 SET name = 'uq', v = v - 5
COMMIT
BEGIN
SELECT * FROM t2 WHERE c || 'rdqdn' >= 'xx'
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 7, 'thf')
INSERT INTO t3 (k) VALUES (9), (8), (25)
INSERT INTO t3 (k, s) VALUES (7, 'riumw'), (20, 'ahef')
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 9, 'lgrd'), (1, 0, -50, NULL)
SELECT name FROM t1 WHERE ((39 < 27) OR (v <= v)) AND ('lmzrq' || name <= 'xwu')
UPDATE t1 SET v = v + 3 WHERE 'eawgi' <= 'qov'
INSERT INTO t3 (k) VALUES (0), (23)
COMMIT
BEGIN
UPDATE t3 SET s = s || 'om' WHERE NOT (s = 'ac')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'jdlwr', n = n - 3
INSERT INTO t3 (k) VALUES (27), (6)
INSERT INTO t3 (k, s) VALUES (7, 'ymb'), (18, NULL), (25, 'q')
DROP TABLE IF EXISTS t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 43, NULL)
INSERT INTO t1 (id, v, name) VALUES (22, -39, 'yc')
SELECT k % 3 AS al0 FROM t3
SELECT a + 4 AS al0 FROM t2 WHERE NOT (c IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 46, 'dcgxn')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -2, 'iui')
UPDATE t2 SET c = 'mhly' WHERE NOT ((n >= -47) AND (c > c))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t3 SET s = 't' WHERE NOT (NOT (k - 2 <> 36))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -18, 'ufsc')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 49, 'bem')
UPDATE t3 SET s = s || 'xtan' WHERE ((k = 46) OR (34 <= 28)) OR (k IS NOT NULL)
UPDATE t3 SET s = 'kbhl'
SELECT b, c, a + 4 AS al2 FROM t2
COMMIT
DELETE FROM t2 WHERE n * 2 < 14
BEGIN
UPDATE t3 SET s = s || 'lgjz'
SELECT * FROM t3 WHERE s IS NULL
SELECT * FROM t1 WHERE (v > -11) AND (('ylmo' || name < 'rvl') AND (name IS NULL))
INSERT INTO t3 (k, s) VALUES (29, 'wxu'), (15, 'bq'), (16, 'u')
SELECT v - 2, v AS al1, name FROM t1 WHERE name || 'qu' > 'nmtde'
UPDATE t1 SET name = 'h' WHERE v + 1 < 6
UPDATE t2 SET c = 'v'
INSERT INTO t3 (k) VALUES (4), (23), (15)
DELETE FROM t2
SELECT -50 AS al0, k FROM t3 WHERE NOT (NOT (s >= s))
UPDATE t3 SET s = s || 'wrpe'
DELETE FROM t2 WHERE c IS NULL
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t1
INSERT INTO t3 (k) VALUES (28), (16), (28)
INSERT INTO t3 (k) VALUES (26), (10)
COMMIT
BEGIN
SELECT * FROM t1 WHERE (NOT (id <> -14)) AND (NOT (id IS NULL))
UPDATE t1 SET name = name || 'kh' WHERE (NOT (v + 5 <> 35)) OR (NOT (name < name))
SELECT id AS al0, v, id + 5 FROM t1 WHERE (id <> -20) OR (id IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 47, NULL)
DELETE FROM t1 WHERE name IS NULL
DELETE FROM t3
UPDATE t3 SET s = s || 'u' WHERE ((k < -25) AND (s || 'k' <= 'egnl')) OR (NOT (k IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -44, NULL)
INSERT INTO t3 (k, s) VALUES (13, 'q'), (15, 'u'), (8, 'ih')
COMMIT
BEGIN
UPDATE t2 SET n = n + 5, c = c || 'pab'
SELECT v AS al0 FROM t1 WHERE ((name <> name) OR (id <> v)) AND ((-47 >= 27) OR (name < name))
SELECT id + 2 FROM t1 WHERE (NOT (id = 8)) OR (NOT (v = id))
INSERT INTO t3 (k, s) VALUES (18, 'tk'), (5, 'mmudt'), (9, 'v')
SELECT s FROM t3
INSERT INTO t1 (id, v, name) VALUES (4, -6, 'sk')
SELECT * FROM t1 WHERE (name >= name) AND (v > v)
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 23, 'gm'), (3, 1, NULL, 'piwif')
SELECT * FROM t1 WHERE NOT ('ovw' >= 'zwnd')
INSERT INTO t3 (k) VALUES (2), (12), (5)
DELETE FROM t3
COMMIT
BEGIN
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (1, -23, 'ywea'), (15, -6, 'mxii'), (0, -8, 'wt')
UPDATE t2 SET n = n + 6, c = 'n' WHERE ((b > -15) OR (a + 8 = 25)) AND (('tdrxb' || c > 'wynes') OR (c > 'utiks'))
DELETE FROM t3 WHERE k - 6 >= -34
UPDATE t2 SET n = n % -3, c = c || 'cmfj'
UPDATE t2 SET n = n - 3, c = 'hqstv' WHERE n < n
UPDATE t2 SET n = 7, c = c || 'j' WHERE n <> a
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -10, 'i'), (6, 5, 38, 'htv'), (6, 0, 48, 'ehsnc')
INSERT INTO t1 (id, v, name) VALUES (14, 7, 'h')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, 47, 'f'), (6, 3, 48, 'rz')
UPDATE t3 SET s = 'lxj' WHERE k % 2 >= 22
UPDATE t2 SET n = n - 5, c = 'ar' WHERE b > -32
INSERT INTO t3 (k) VALUES (12)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (23, 'cfy'), (1, 'mb'), (1, 'r')
COMMIT
BEGIN
SELECT c FROM t2 WHERE c = c
DELETE FROM t3 WHERE k IS NULL
SELECT * FROM t1 WHERE name < name
DELETE FROM t2 WHERE NOT ('qpg' <= 'fdnx')
SELECT a FROM t2 WHERE NOT (NOT (a >= b))
DELETE FROM t1 WHERE (name < 'ko') AND (name <= 'e')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -16, 'yq'), (0, 4, 29, 'cdf')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 23, 'x'), (1, 2, 42, 'sly')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -30, 'e')
INSERT INTO t3 (k, s) VALUES (29, 'ktbo')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -39, 'yz'), (3, 2, -30, 'gs')
SELECT * FROM t3 WHERE NOT (k > k)
INSERT INTO t1 (id, v, name) VALUES (24, -30, 'pruvy'), (14, NULL, 'qjlcu'), (1, 4, 'z')
SELECT a, c FROM t2 WHERE 'mxnj' >= 'poadr'
INSERT INTO t3 (k) VALUES (3), (26)
SELECT id FROM t1 WHERE ((v % 2 < 0) AND (v > v)) OR (v IS NULL)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v % 2
COMMIT
BEGIN
UPDATE t1 SET name = name || 'smcf', v = v % 3 WHERE (NOT (name IS NOT NULL)) AND ((v IS NULL) AND (v <> id))
SELECT k, s FROM t3 WHERE s <= s
SELECT * FROM t2 WHERE (b = a) AND ((a <= n) OR (c >= c))
SELECT id + 7 FROM t1 WHERE (name <> name) OR ((name = 'dlfb') OR (-41 <= 31))
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -13, 'zl'), (3, 6, 41, 'mt'), (2, 5, NULL, 'eghqv')
DELETE FROM t3 WHERE k >= 43
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (0, 'v'), (8, 'q')
SELECT k AS al0 FROM t3 WHERE k + 6 <= 12
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n + 7, c = 'c' WHERE n IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, NULL, 'pc')
UPDATE t1 SET name = 'qjk', v = v % 3 WHERE NOT ((name IS NOT NULL) AND (name || 'g' < 'ucn'))
UPDATE t1 SET name = name || 'kua' WHERE ((id <= v) OR (id <= 28)) OR (id + 9 = -40)
INSERT INTO t1 (id, v, name) VALUES (1, -45, 'xrwjm'), (5, -12, 'nwzi')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT name, id AS al1, v / 3 AS al2 FROM t1 WHERE (v = v) AND (name = name)
SELECT k AS al0, s FROM t3 WHERE NOT (k IS NULL)
DELETE FROM t1
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (6)
SELECT c, b + 3, c FROM t2 WHERE NOT (c <= c)
SELECT name FROM t1
UPDATE t2 SET c = c || 'rjrfi', n = n - 2 WHERE (n + 6 > 5) AND (('dvhrn' || c >= 'atx') OR (c <> c))
SELECT * FROM t3 WHERE s <> s
UPDATE t1 SET name = name || 'xwzbb', v = v + 9 WHERE (NOT (name || 'gmpau' <= 'kzj')) AND (NOT (name IS NOT NULL))
DELETE FROM t2 WHERE ((b % 7 = 24) AND (b = 17)) OR (b IS NULL)
UPDATE t1 SET v = v - 9
INSERT INTO t1 (id, v, name) VALUES (23, -8, 'mr'), (-1, -42, 'hvo')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (18, 8, 'ud'), (22, 8, 'gk'), (31, 49, NULL)
UPDATE t2 SET c = c || 'am', n = 27 WHERE NOT ((b <= a) AND ('yym' < 'yz'))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (38, 48, 'zfh'), (0, 36, 'dnvo')
SELECT n + 6 FROM t2 WHERE NOT (c IS NULL)
DELETE FROM t2 WHERE c >= c
INSERT INTO t1 (id, v, name) VALUES (9, 23, 'eo')
ROLLBACK
BEGIN
DELETE FROM t2 WHERE b < n
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 5, 'qqzgz')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 10, 'axs'), (3, 5, 29, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT -9 AS al0, n, b FROM t2 WHERE NOT (c IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 20, 'i'), (0, 5, 36, 'bl')
INSERT INTO t1 (id, v, name) VALUES (28, 2, 'c'), (24, -1, 'etfgt')
UPDATE t1 SET v = v + 5, name = name || 'if' WHERE v = -23
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -38, 'stry')
SELECT s, k FROM t3 WHERE k * 2 < 28
INSERT INTO t3 (k) VALUES (16)
INSERT INTO t3 (k) VALUES (7), (28)
INSERT INTO t1 (id, v, name) VALUES (8, 15, 'y'), (-1, 27, 'wpbnr')
DELETE FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 5, 'qf'), (0, 1, 11, 'apa')
INSERT INTO t3 (k, s) VALUES (28, 'lnqe'), (15, 'b'), (9, 'eg')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -3, 'lw')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 13, 'cfl')
DROP TABLE IF EXISTS t2
SELECT id, v + 9 AS al1, id FROM t1 WHERE NOT (id < -8)
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 3, 'xtl'), (2, 0, 46, 'lyyp')
UPDATE t3 SET s = s || 'mb'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 2, 'g'), (0, 3, -15, 'dmsve'), (1, 1, 41, 'zl')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -34, 'czc'), (6, 4, 3, 'caej')
SELECT * FROM t3
UPDATE t2 SET n = 0, c = c || 'smt' WHERE (NOT ('f' || c <= 'txl')) OR (b * 2 <= -42)
INSERT INTO t3 (k) VALUES (27), (9)
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 33, NULL), (5, 1, 19, 'fzb'), (4, 2, NULL, 'khsuo')
UPDATE t3 SET s = s || 'rqvh'
UPDATE t1 SET name = name || 'x', v = v + 5
SELECT v - 7 AS al0 FROM t1 WHERE name < name
UPDATE t1 SET v = v % 3, name = name || 'uezu' WHERE NOT ((name = name) OR (v + 6 = -11))
SELECT * FROM t2 WHERE NOT (a % 3 <> -42)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'ubz')
UPDATE t3 SET s = 'u'
COMMIT
SELECT name FROM t1
BEGIN
SELECT b % -3, n, c FROM t2 WHERE a % -3 <> -1
SELECT * FROM t1 WHERE (NOT (id > -16)) OR (name >= 'tpn')
UPDATE t3 SET s = s || 'jci'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT n + 6 AS al0, c, c FROM t2
DELETE FROM t1 WHERE v IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -21, NULL), (3, 2, -44, 'tazds'), (2, 6, 16, NULL)
SELECT v FROM t1 WHERE NOT ((name || 'gbw' > 'ijrj') OR (id * 2 >= 30))
SELECT * FROM t2
COMMIT
SELECT a FROM t2 WHERE c > c
INSERT INTO t3 (k, s) VALUES (14, 'puum'), (21, NULL), (21, 'vzu')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE n < -26
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 5, 'jqhf'), (6, 3, -24, 'sgb')
COMMIT
UPDATE t2 SET n = n - 9, c = 'tv' WHERE ((c IS NULL) AND (a IS NOT NULL)) OR (NOT (b <> n))
BEGIN
SELECT c FROM t2 WHERE n * 2 <> -13
INSERT INTO t3 (k, s) VALUES (5, 'ezzw')
DELETE FROM t2 WHERE n IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (7, -46, 'x')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT a % 2 AS al0 FROM t2 WHERE (a <= 8) OR (c IS NOT NULL)
UPDATE t3 SET s = 'u' WHERE k IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 34, 'hhf')
INSERT INTO t1 (id, v, name) VALUES (25, -46, 'gjzw'), (37, 35, 'hzkm'), (39, 3, 'gd')
INSERT INTO t3 (k, s) VALUES (13, 'ytic'), (4, 'inet'), (23, NULL)
SELECT k AS al0, s, k FROM t3 WHERE s >= s
DELETE FROM t1
COMMIT
BEGIN
SELECT * FROM t3 WHERE NOT (NOT (k > k))
INSERT INTO t1 (id, v, name) VALUES (-3, -33, 'jm'), (11, -9, 'rf'), (2, 17, 'o')
SELECT a, b, c FROM t2 WHERE a <= a
INSERT INTO t1 (id, v, name) VALUES (35, 27, NULL), (25, 48, 'qpbvc'), (18, -43, NULL)
INSERT INTO t3 (k) VALUES (11)
COMMIT
SELECT * FROM t2 WHERE NOT (NOT (b <= n))
UPDATE t1 SET name = NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b AS al0, c, 22 AS al2 FROM t2 WHERE (a = 30) OR (a = 8)
ROLLBACK
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (4, 'zrliv'), (10, 'opg')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE a + 4 >= -33
SELECT id - 6 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -14, 'qpmvb'), (2, 4, -25, 'wnjw')
UPDATE t1 SET v = -23 WHERE (name <= name) OR (v IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 35, 'ejzv'), (0, 6, -12, 'qeksn'), (5, 1, 6, 'wsmou')
INSERT INTO t3 (k, s) VALUES (28, 'crhfa'), (3, 'ue')
SELECT a, b, c FROM t2
COMMIT
UPDATE t1 SET name = name || 'gbsyw', v = v - 7
INSERT INTO t3 (k) VALUES (25)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (19, NULL), (3, 'mfroy')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, NULL, 'xeucx'), (4, 6, 21, 'nhyb')
UPDATE t3 SET s = 't' WHERE NOT (NOT (k <> -32))
SELECT name, id, 43 FROM t1 WHERE NOT (name || 'yzw' = 'nv')
INSERT INTO t3 (k) VALUES (12)
INSERT INTO t3 (k, s) VALUES (16, 'nsrn'), (13, 'aj')
SELECT * FROM t1 WHERE ((name < name) OR (name = 'y')) OR ((name <> name) OR (name IS NOT NULL))
DELETE FROM t1
UPDATE t1 SET v = -5
COMMIT
UPDATE t3 SET s = 'nkj'
UPDATE t1 SET v = v + 3 WHERE v <> v
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'cxjm'), (26, 'foe')
INSERT INTO t1 (id, v, name) VALUES (18, -32, 'po'), (-1, NULL, 'rw')
UPDATE t3 SET s = 'sqe' WHERE (NOT (k > k)) OR ((s <> s) OR (k + 5 = 46))
ROLLBACK
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (27, 'f'), (23, 'ng')
SELECT id, id % 7, name FROM t1
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 27, 'ncke'), (0, 3, NULL, 'zzq'), (6, 2, NULL, 'jvqo')
INSERT INTO t1 (id, v, name) VALUES (20, -5, 'dy')
INSERT INTO t3 (k) VALUES (6), (27), (9)
UPDATE t2 SET c = 'lwbz', n = n - 8 WHERE b IS NOT NULL
SELECT * FROM t3 WHERE k <= k
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, NULL, 'pu'), (5, 2, -9, 'y')
COMMIT
INSERT INTO t3 (k) VALUES (8), (21)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 39, 'mnio')
UPDATE t3 SET s = 'v' WHERE s > s
INSERT INTO t3 (k, s) VALUES (6, 'es'), (1, 'z'), (24, 'wbmw')
INSERT INTO t3 (k) VALUES (28), (21)
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (2, 'sf'), (17, 'vjtq'), (7, 'mzokm')
SELECT * FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (22, NULL), (0, 'khac'), (5, 'uh')
ROLLBACK
BEGIN
SELECT 49 FROM t2 WHERE n % -3 <= -10
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, 18, NULL), (1, 2, -19, NULL), (5, 2, 40, 'z')
UPDATE t1 SET name = name || 'smjz' WHERE NOT (id <> -48)
DELETE FROM t3 WHERE k IS NULL
DELETE FROM t1 WHERE ((v IS NOT NULL) AND (v % -3 > -40)) AND ((id <= v) AND (v IS NULL))
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'gd'), (1, -43, 'sq'), (5, 23, 'z')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (14, NULL)
SELECT id FROM t1 WHERE (v * 2 <= -10) AND (name <> name)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET name = 'dmou' WHERE (name >= name) OR (id < id)
UPDATE t3 SET s = s || 'rc'
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (15, 9, 'tj')
SELECT n, n FROM t2 WHERE a > n
COMMIT
BEGIN
UPDATE t2 SET n = n % 7
INSERT INTO t3 (k) VALUES (12), (24)
UPDATE t1 SET name = name || 'ppstw' WHERE ((v + 5 = 49) AND (id <> -25)) OR (v IS NULL)
SELECT * FROM t3 WHERE NOT ((k = -1) AND (k < 40))
INSERT INTO t1 (id, v, name) VALUES (39, 48, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -31, 'vqt'), (6, 1, -27, NULL), (2, 3, 32, 'fnv')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 36, 'xxm'), (6, 3, -30, 'h'), (0, 2, -33, 'o')
SELECT name, v AS al1 FROM t1 WHERE (('ej' || name > 'r') OR (id > -37)) AND ('s' || name > 'kkj')
SELECT * FROM t2 WHERE n + 3 <= 22
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1 WHERE name >= name
SELECT * FROM t2 WHERE b = a
UPDATE t3 SET s = s || 'gwoc' WHERE NOT (NOT (k = -43))
INSERT INTO t3 (k) VALUES (4)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE NOT ((k + 9 = 27) OR (k <= 14))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT a, n FROM t2 WHERE NOT (a + 2 = -44)
SELECT s, k + 8 FROM t3 WHERE s <> s
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'dk'), (-5, -15, 's'), (20, 47, 'lare')
SELECT * FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -13, 'ofp'), (4, 1, -16, 'n'), (0, 3, 46, 'dfwl')
COMMIT
BEGIN
SELECT -7, id AS al1 FROM t1 WHERE v - 4 = -5
SELECT s FROM t3 WHERE s IS NULL
INSERT INTO t3 (k, s) VALUES (5, 'bj')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 11, 'dewlm'), (5, 5, 14, 'itm')
INSERT INTO t3 (k, s) VALUES (15, 'f'), (15, NULL), (18, 'dyf')
SELECT * FROM t2 WHERE NOT ((c = c) OR (c < c))
INSERT INTO t1 (id, v, name) VALUES (22, -39, 'hq'), (33, -9, 'i')
COMMIT
BEGIN
UPDATE t1 SET v = v + 7, name = 'fd' WHERE name || 'iobiw' = 'wkeg'
DELETE FROM t1 WHERE id < v
UPDATE t3 SET s = s || 'h' WHERE k + 2 < -27
INSERT INTO t3 (k, s) VALUES (25, 'wzj'), (23, 'dvjn')
SELECT b - 4 AS al0 FROM t2 WHERE (b < n) OR ((c || 'a' <> 'hp') OR (n + 5 < 21))
COMMIT
BEGIN
SELECT id / 2 FROM t1
INSERT INTO t3 (k, s) VALUES (28, 'rqga')
INSERT INTO t3 (k) VALUES (12)
UPDATE t2 SET n = n % 7
ROLLBACK
UPDATE t3 SET s = s || 'hxcri' WHERE NOT (k >= -42)
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (6, 'utk')
COMMIT
BEGIN
DELETE FROM t2 WHERE (c > c) OR ((b IS NOT NULL) AND (c = c))
UPDATE t2 SET n = n - 4 WHERE (NOT (a = n)) OR (c < c)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = s || 'rrc' WHERE k <> k
INSERT INTO t1 (id, v, name) VALUES (6, -30, 'q'), (-5, 46, 'md'), (36, 50, 'dzvhn')
DELETE FROM t1 WHERE v < v
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2 WHERE 'tqd' || c = 'iw'
SELECT * FROM t3 WHERE s < s
SELECT * FROM t3 WHERE s IS NULL
SELECT a AS al0, n AS al1 FROM t2 WHERE ((a + 5 = 23) AND (n <> n)) OR (NOT (a < b))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = 'okp'
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (34, -29, 'p')
UPDATE t3 SET s = 'pth'
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -42, 'i'), (2, 2, 38, 'wwv'), (2, 6, -21, 'a')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
DELETE FROM t2 WHERE b >= 50
BEGIN
SELECT k, s FROM t3 WHERE (k + 4 <= -1) OR ('ub' = 'pehek')
SELECT a FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 12, NULL), (4, 5, -12, 'ay')
UPDATE t2 SET n = n - 3, c = 'l' WHERE n + 9 = 35
DELETE FROM t2 WHERE c > c
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b AS al0, n, a - 8 AS al2 FROM t2 WHERE n >= a
SELECT * FROM t3 WHERE (s > s) OR (k IS NOT NULL)
UPDATE t2 SET c = 'aodjx', n = n % 7
SELECT name, id AS al1, name FROM t1 WHERE ((id <= id) AND ('avbv' >= 'xumgd')) OR (NOT (name >= name))
DELETE FROM t2 WHERE n >= b
COMMIT
BEGIN
DELETE FROM t2 WHERE a <> n
INSERT INTO t3 (k) VALUES (25), (14)
UPDATE t2 SET n = n + 8
SELECT c, c, b FROM t2 WHERE NOT ((b * 2 > -24) AND (b * 3 < 37))
DELETE FROM t1 WHERE (name || 'kxor' <> 'hcie') AND (name > name)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -6, 'mft'), (1, 4, NULL, 'mawlb')
UPDATE t1 SET name = name || 'sgg' WHERE NOT ((name IS NULL) AND (v > 21))
INSERT INTO t3 (k, s) VALUES (7, NULL), (14, 'gpt')
SELECT id, name FROM t1 WHERE name = name
UPDATE t2 SET c = c || 'yvkv', n = n - 5 WHERE a + 1 <= -2
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 17, 'i')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 20, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k - 5, k, k FROM t3
SELECT k, s FROM t3 WHERE k = k
SELECT * FROM t1
DELETE FROM t3 WHERE NOT (k < -27)
SELECT -37, b + 4, a + 9 AS al2 FROM t2 WHERE ((c < c) AND (a >= b)) OR (a = -22)
UPDATE t1 SET v = v + 8, name = 'rzlre' WHERE (NOT (name > name)) OR ((name IS NOT NULL) AND (id <> 21))
INSERT INTO t1 (id, v, name) VALUES (-1, -33, 'fv'), (0, NULL, 'fwxhg')
INSERT INTO t3 (k, s) VALUES (28, 'w'), (18, 'tuw'), (27, 'zwom')
DELETE FROM t2 WHERE NOT (b > 9)
SELECT * FROM t3
COMMIT
BEGIN
SELECT k FROM t3 WHERE NOT (s || 'nvkil' < 'gzmd')
SELECT b + 2 FROM t2 WHERE b < n
SELECT n / -3 AS al0, a FROM t2
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
BEGIN
UPDATE t2 SET c = c || 'dwi', n = 43
UPDATE t2 SET c = c || 'sq' WHERE 'zpme' || c <= 'se'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'vjlux'
SELECT * FROM t1
SELECT * FROM t1 WHERE (name > 'frz') OR (name <> name)
DELETE FROM t3 WHERE k >= k
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (32, -46, 'puwl')
COMMIT
DELETE FROM t3
BEGIN
UPDATE t1 SET v = v - 5 WHERE NOT (id >= v)
SELECT v, id % 2 AS al1, id FROM t1 WHERE (name > 'hok') AND (id + 4 > -23)
SELECT n, n, b FROM t2
SELECT * FROM t3
UPDATE t2 SET c = 'bsxks', n = n - 8 WHERE c || 'vqy' >= 'di'
SELECT 10 FROM t1
COMMIT
BEGIN
DELETE FROM t1
DELETE FROM t1 WHERE v = 3
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -17, 'b'), (2, 5, -3, 'x')
SELECT c, n / -3 FROM t2 WHERE (a + 6 >= -49) OR (a = a)
UPDATE t2 SET n = n % 2, c = 'l' WHERE a = 2
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = v % 2, name = name || 'jngaf'
INSERT INTO t3 (k, s) VALUES (24, 'e')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -25, 'pqwby'), (0, 5, NULL, 'qzxu')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 1, 'mvmow'), (5, 2, -6, 'z')
SELECT * FROM t2 WHERE NOT (c > 'zzxdf')
COMMIT
BEGIN
SELECT c, n, b / 2 AS al2 FROM t2
UPDATE t2 SET n = n + 7, c = c || 'wod' WHERE 'psqvn' <> 'qgye'
DELETE FROM t3 WHERE -3 > 43
DELETE FROM t3
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -45, 'wpu')
COMMIT
DELETE FROM t1
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'izl'), (9, 'r'), (13, 't')
SELECT b, b FROM t2 WHERE a <> b
UPDATE t2 SET n = n % 7 WHERE n * 2 = -15
SELECT * FROM t1 WHERE (35 >= -45) AND (id < 45)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (15, 33, 'csns')
INSERT INTO t3 (k, s) VALUES (20, 'wfav'), (21, 'slnxa'), (25, 'bo')
INSERT INTO t3 (k) VALUES (29)
SELECT * FROM t3 WHERE (k = -7) OR (NOT (k = 38))
SELECT a, b FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -5, 'tl'), (6, 1, 0, 'hl')
INSERT INTO t3 (k, s) VALUES (28, 'nd')
INSERT INTO t3 (k, s) VALUES (21, 'uz')
UPDATE t2 SET n = n + 2, c = c || 'edje' WHERE NOT ((c <= c) OR (c = c))
COMMIT
BEGIN
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (7, 'pwwz'), (2, 'fb')
UPDATE t1 SET name = name || 'ji', v = v - 2 WHERE NOT ((name || 'pf' <= 'cd') OR (name < name))
SELECT * FROM t3 WHERE (NOT (s IS NULL)) OR ((k <> k) OR (s || 'xxe' > 'ieny'))
SELECT * FROM t1 WHERE name = name
UPDATE t1 SET v = v - 6, name = name || 'bn' WHERE id * 3 > 4
SELECT id - 7 FROM t1 WHERE (id > v) OR (id * 3 < 11)
DELETE FROM t3 WHERE (NOT (k + 5 = -37)) OR (('hzc' || s <= 'qb') AND (s IS NOT NULL))
SELECT * FROM t3
COMMIT
UPDATE t1 SET v = v % -3, name = 'fngjc' WHERE (NOT ('ko' || name <= 'zlq')) AND (name <> name)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a + 1, n - 2 FROM t2 WHERE NOT ((n = a) OR (a IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (37, 13, 'gc'), (22, 45, 'bxya'), (-5, NULL, 'hcyo')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4, name = name || 'hqkax'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'hsq' WHERE (k < -40) AND ((k < k) OR (s >= s))
INSERT INTO t3 (k) VALUES (11)
SELECT * FROM t2 WHERE 36 >= -41
DELETE FROM t3 WHERE ((s = s) AND (k <> k)) OR (k IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -21, 'jm'), (6, 1, 39, 'moru'), (5, 6, NULL, 'peoq')
SELECT * FROM t1 WHERE (name >= name) AND (NOT (name IS NOT NULL))
SELECT * FROM t2
UPDATE t1 SET v = v % 7, name = 'okl' WHERE id = -9
COMMIT
INSERT INTO t3 (k, s) VALUES (29, 'eylf'), (5, 'ksv')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id, id - 5 AS al1 FROM t1 WHERE (NOT (v + 9 <> 1)) OR (id - 3 < 46)
DELETE FROM t1
DELETE FROM t3 WHERE NOT (k = k)
UPDATE t3 SET s = s || 'pajr'
SELECT k + 6 AS al0 FROM t3 WHERE NOT ((s > s) OR (k - 3 <= 17))
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -38, 'rdqdj')
SELECT * FROM t3 WHERE NOT ((s IS NOT NULL) OR (s IS NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (7, 'at')
INSERT INTO t1 (id, v, name) VALUES (7, 18, 'vawy'), (18, -39, 'yu'), (27, -4, 'r')
DROP TABLE IF EXISTS t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -12, 'glj'), (4, 0, 44, 'hscbd')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
DELETE FROM t1
DELETE FROM t2 WHERE c || 'yq' < 'eoca'
UPDATE t3 SET s = s || 'nc' WHERE k - 9 <> -31
INSERT INTO t3 (k) VALUES (28)
SELECT * FROM t3 WHERE s || 'b' = 'jxbuy'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -47, NULL), (4, 6, -49, 'yo'), (2, 0, -13, 'b')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (6, 'e'), (11, 'kyu'), (8, 'cxs')
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t1 (id, v, name) VALUES (27, 0, 'rknea'), (25, -50, 'tx'), (24, 19, 'qgma')
SELECT c FROM t2
UPDATE t2 SET n = n % 2
INSERT INTO t3 (k) VALUES (9), (12), (2)
INSERT INTO t1 (id, v, name) VALUES (21, 9, 'rvgcv'), (12, NULL, 'kphll')
COMMIT
BEGIN
SELECT s FROM t3 WHERE s || 'u' <> 'ih'
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'irbgn')
UPDATE t1 SET v = v % 7 WHERE (NOT ('vbu' > 'zu')) AND (('qrmx' = 'civu') OR (id <= v))
INSERT INTO t3 (k, s) VALUES (12, 'vuevw'), (12, NULL)
UPDATE t2 SET c = NULL, n = -9 WHERE NOT (n + 8 < 32)
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 44, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t2 WHERE NOT ('t' < 'i')
INSERT INTO t3 (k) VALUES (22)
SELECT id - 1 AS al0, v, v FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b AS al0, n + 2 AS al1 FROM t2
INSERT INTO t3 (k) VALUES (0)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t3 SET s = s || 'gl'
UPDATE t1 SET v = v + 1, name = name || 'hujyq'
SELECT * FROM t2 WHERE ('iwl' = 'jtw') OR ((b = 14) OR (c IS NULL))
SELECT a, a + 5, a FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT v FROM t1 WHERE NOT (NOT (v > -12))
INSERT INTO t1 (id, v, name) VALUES (18, NULL, 'zjfxz'), (37, 10, 'bl')
SELECT * FROM t3 WHERE ((k % -3 >= -28) AND ('u' = 'gz')) AND ((k % 3 > -42) OR (k > k))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b, n FROM t2 WHERE NOT (NOT (n IS NOT NULL))
SELECT b % 7 FROM t2
INSERT INTO t1 (id, v, name) VALUES (34, 21, 'diov'), (12, -6, 'hq')
UPDATE t1 SET v = v + 4, name = 'm' WHERE v < id
SELECT * FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t3 WHERE (k > k) AND (NOT (k IS NOT NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'ikf')
SELECT k + 4, k FROM t3
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, 3, 'tp'), (14, 28, 'gusjt')
UPDATE t1 SET name = 'qefox'
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, NULL, 'sbnk'), (1, 5, 21, 'jy')
UPDATE t3 SET s = 's' WHERE s IS NOT NULL
INSERT INTO t3 (k, s) VALUES (5, 'd'), (28, 'uiza')
DELETE FROM t2 WHERE NOT ((n <> b) OR (c = c))
SELECT a FROM t2 WHERE b > n
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, NULL, NULL)
DELETE FROM t2 WHERE NOT ('kb' || c > 'aqw')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = s || 'vwgab' WHERE (NOT (k < k)) AND (NOT (k < -44))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 14, 'j')
UPDATE t1 SET v = v % 2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT -43 FROM t3
DELETE FROM t2 WHERE 'cabgp' <> 'a'
SELECT k, k - 3 AS al1, k - 1 AS al2 FROM t3 WHERE NOT ((k > -5) AND (k IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -43, 'ub'), (4, 6, -10, NULL), (5, 2, -14, 'jc')
UPDATE t3 SET s = 'sia' WHERE k < k
DROP TABLE IF EXISTS t3
SELECT name FROM t1 WHERE NOT (name IS NOT NULL)
COMMIT
BEGIN
UPDATE t2 SET n = n - 9, c = 'umu' WHERE c = c
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -14, 'yvkez')
INSERT INTO t1 (id, v, name) VALUES (22, -35, 'eqpeh'), (29, 47, 'aqo')
ROLLBACK
BEGIN
UPDATE t2 SET c = c || 'vfg' WHERE c >= 'lio'
SELECT * FROM t3 WHERE NOT (k * 2 >= -4)
DELETE FROM t1 WHERE (id IS NOT NULL) OR (name IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (1, 'cmzs'), (22, 'ittya')
UPDATE t1 SET name = name || 'hhbh' WHERE v < 23
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
DELETE FROM t2 WHERE a + 9 <= -24
BEGIN
DELETE FROM t3
SELECT b - 3 AS al0, a FROM t2 WHERE (c < 'n') AND (NOT (a > b))
DELETE FROM t2 WHERE NOT ((c > c) AND (c >= c))
SELECT name, v, v + 7 AS al2 FROM t1 WHERE id > 33
INSERT INTO t1 (id, v, name) VALUES (40, 7, 'sz'), (4, -32, 'w'), (17, 29, 'byr')
SELECT a AS al0 FROM t2 WHERE c = 'gdaf'
INSERT INTO t1 (id, v, name) VALUES (1, 15, NULL), (18, 46, 'kygnr'), (23, -1, 'c')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, NULL, 'da'), (2, 29, 'jsbsz'), (10, -9, 'qz')
UPDATE t3 SET s = 'w'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t2 WHERE NOT (-43 < 27)
ROLLBACK
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v - 4 AS al0, v FROM t1 WHERE v > id
SELECT s FROM t3 WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'ebf')
UPDATE t3 SET s = s || 'ctd' WHERE 'nfhea' = 'micav'
UPDATE t1 SET name = name || 'tivad' WHERE ((name || 'ibah' = 'nvjw') OR ('vfwi' > 't')) OR (NOT (name IS NULL))
DROP TABLE IF EXISTS t1
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET n = -33 WHERE NOT (NOT (c > 'choin'))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'lqyp' WHERE NOT ((s < 'bqfpe') AND (k + 6 = -5))
SELECT k + 1, k + 1, k FROM t3 WHERE k % 7 < 31
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE n = b
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, NULL, 'mx'), (0, 1, -10, 'j'), (2, 1, 33, NULL)
INSERT INTO t3 (k) VALUES (9), (15), (4)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 50, 'zda')
COMMIT
BEGIN
UPDATE t1 SET name = name || 'a', v = 3 WHERE (id >= 28) OR (-23 <= 12)
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -3, 'pesq')
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t2
COMMIT
BEGIN
DELETE FROM t3
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3
SELECT * FROM t2 WHERE NOT ((c IS NOT NULL) OR (c || 'qyr' < 'qh'))
INSERT INTO t3 (k, s) VALUES (22, 'uee')
SELECT -3, k, 0 AS al2 FROM t3 WHERE (k = k) OR ((k IS NOT NULL) AND (k < 33))
DELETE FROM t3 WHERE ((k < k) OR ('klpqn' || s = 'zdddc')) OR (NOT (k >= k))
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 48, 'kfg'), (6, 1, -16, 'otip')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -12, 'ooak'), (1, 0, NULL, 'gnmr')
DELETE FROM t2 WHERE NOT (NOT (c IS NOT NULL))
SELECT * FROM t2 WHERE ((c <= 'gsm') OR (b IS NULL)) AND (34 <= -33)
DROP TABLE t2
INSERT INTO t3 (k, s) VALUES (7, 'a'), (9, 'nkvla')
SELECT v AS al0, v FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t1 (id, v, name) VALUES (35, 41, 'z'), (31, 46, 'ar')
SELECT s FROM t3 WHERE ((k = 9) AND (s || 'kwi' > 'yltvo')) AND ((k >= 45) AND (k >= 33))
UPDATE t3 SET s = s || 'pikfv' WHERE (k >= -20) AND (NOT (k < k))
INSERT INTO t3 (k, s) VALUES (23, NULL), (7, 'oin')
SELECT a, n, c FROM t2 WHERE b IS NOT NULL
UPDATE t3 SET s = 'jqkyw' WHERE (k > -30) AND ((k IS NULL) OR (s > s))
SELECT k AS al0, k + 2 FROM t3 WHERE (k IS NULL) OR (NOT (k IS NOT NULL))
SELECT name, v FROM t1 WHERE NOT (v - 3 > -17)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (31, -19, 'blr'), (7, NULL, NULL), (36, -37, 'djel')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, NULL, 'if')
INSERT INTO t1 (id, v, name) VALUES (4, -14, NULL), (20, -41, NULL)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = n % 2 WHERE n <> 18
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-4, 48, 'dr'), (19, 8, 'pydk'), (3, -9, 'suur')
BEGIN
SELECT n, n FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE (('moem' || name < 'dm') OR (id = id)) AND (v < id)
DELETE FROM t3 WHERE (NOT (46 >= 42)) AND ((k <= -40) AND (k > k))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t3 SET s = 'pftf' WHERE s <> s
INSERT INTO t1 (id, v, name) VALUES (35, -10, 'bnl')
INSERT INTO t3 (k, s) VALUES (5, 'al')
SELECT k AS al0 FROM t3 WHERE ((k = 10) OR (s >= s)) AND ((k <> -27) AND (k + 8 > -35))
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 0, 'ze'), (5, 1, 47, 'og'), (2, 4, NULL, 'bc')
SELECT c, c FROM t2 WHERE NOT ((a <> -43) AND (c IS NOT NULL))
UPDATE t1 SET name = name || 'oiqr'
COMMIT
DROP TABLE IF EXISTS t3
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -11, 'e'), (5, 5, -30, 'xcp'), (3, 2, 43, 'ebgtt')
INSERT INTO t1 (id, v, name) VALUES (3, 38, NULL), (-4, -16, 'bxmvm'), (11, -23, 'qmd')
UPDATE t3 SET s = s || 'aw' WHERE k <= -26
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 32, 'zv'), (2, 4, 5, NULL), (1, 2, -39, 'qtitd')
DELETE FROM t2 WHERE c < c
SELECT b, n AS al1 FROM t2
DROP TABLE t3
UPDATE t1 SET v = v - 2 WHERE (v < 32) AND ((v * 2 < 15) OR (name <= name))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -39, NULL), (0, 1, -32, 'zam'), (2, 3, -20, 'xr')
ROLLBACK
UPDATE t3 SET s = 'hpmaq'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -30, 'ngx')
UPDATE t1 SET v = v - 6, name = 'o'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, -21, 'hhsie'), (17, -29, 'h'), (21, -35, 'd')
UPDATE t1 SET name = NULL WHERE name || 'lqkaf' >= 'yl'
INSERT INTO t3 (k, s) VALUES (25, 'lbqi')
SELECT k / 7, s, k + 3 AS al2 FROM t3 WHERE s > s
INSERT INTO t3 (k, s) VALUES (17, 'qm'), (22, 'er')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -33, 'lxcsn'), (1, 3, 32, 'tfby'), (4, 5, NULL, 'rag')
SELECT v, id - 2 AS al1, id AS al2 FROM t1
DELETE FROM t2 WHERE c = c
SELECT * FROM t1 WHERE 'iq' >= 'fxqao'
DELETE FROM t1
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (25, 'wzfd')
COMMIT
BEGIN
UPDATE t1 SET name = name || 'av' WHERE name IS NOT NULL
UPDATE t3 SET s = s || 'qgac'
INSERT INTO t1 (id, v, name) VALUES (5, 41, 'scdx'), (33, NULL, 'zchny')
SELECT n / 3 FROM t2 WHERE 's' || c = 'j'
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, NULL, 'ac')
INSERT INTO t3 (k, s) VALUES (15, 'x')
INSERT INTO t3 (k) VALUES (22), (16)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT b, -47 AS al1 FROM t2
SELECT 49, v, v - 2 AS al2 FROM t1 WHERE ((name || 'yfjfu' < 'zqah') OR (v - 1 <= 39)) AND (-45 <= 15)
COMMIT
BEGIN
DROP TABLE IF EXISTS t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t2
SELECT k, k, k % 2 AS al2 FROM t3 WHERE s >= 'gdyqe'
UPDATE t3 SET s = 'pna' WHERE (k + 7 < -14) OR ((k * 3 >= -39) OR ('no' >= 'jw'))
DELETE FROM t3 WHERE k % 3 <> -3
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -19, 'ejt')
UPDATE t3 SET s = s || 'rj' WHERE k + 9 = 22
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT 26 AS al0, name, id - 6 FROM t1
INSERT INTO t1 (id, v, name) VALUES (2, -10, 'byhzq'), (19, -46, NULL), (21, 45, 'ijgox')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n % 7 WHERE NOT (b <= 31)
SELECT id + 2 AS al0, id AS al1, name FROM t1 WHERE name < name
SELECT b AS al0, n - 3 FROM t2 WHERE (n IS NOT NULL) AND (('gyj' || c < 'ru') AND (n IS NOT NULL))
DELETE FROM t2 WHERE n <> n
UPDATE t1 SET name = 'uhuv', v = v % 2
SELECT s, k, k FROM t3 WHERE (k = k) AND (('q' || s = 'aqj') AND (k <> -30))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 33, 'bovfj'), (4, 6, 4, 'loibh'), (3, 3, 6, 'ylm')
INSERT INTO t1 (id, v, name) VALUES (31, 10, 'yhnx'), (10, -27, NULL)
SELECT c, -36 AS al1 FROM t2 WHERE (c = c) OR (('h' >= 'ycyj') OR (c < 'ioc'))
INSERT INTO t3 (k, s) VALUES (26, 'mv'), (14, 'oop')
SELECT k + 6 AS al0 FROM t3 WHERE k = k
UPDATE t3 SET s = 'rbybq' WHERE NOT ((k < k) AND (s > s))
COMMIT
BEGIN
SELECT k AS al0, k, k FROM t3
DELETE FROM t3 WHERE NOT (NOT (s || 'kmta' <> 'dlf'))
SELECT * FROM t3 WHERE k % 3 <> -31
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (17, 'z'), (9, 'meikk')
DELETE FROM t1
INSERT INTO t3 (k) VALUES (8), (9), (20)
SELECT * FROM t1
INSERT INTO t3 (k) VALUES (23), (28), (19)
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 37, 'ewgx'), (0, 2, -13, 'u'), (3, 3, 40, 'ejhw')
UPDATE t1 SET v = v % 2
SELECT name FROM t1
INSERT INTO t1 (id, v, name) VALUES (13, -37, 'ifgfz')
SELECT name FROM t1 WHERE v % 7 <> -41
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -2, 'qdjon'), (5, 3, -16, 'n'), (2, 2, 5, 'lvp')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, -49, 'kvj')
SELECT * FROM t3 WHERE NOT ((k % 2 >= 34) OR (k IS NULL))
DELETE FROM t2 WHERE NOT (NOT (c = 'yz'))
UPDATE t1 SET v = v + 3, name = name || 'avvj' WHERE v % 2 <> -25
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE k > 42
UPDATE t3 SET s = 'xvqfg' WHERE NOT ((k % -3 <= 33) OR ('dg' || s <= 'nvru'))
UPDATE t1 SET name = 'ib', v = -39 WHERE id IS NOT NULL
UPDATE t2 SET n = n + 3 WHERE (n <> -20) OR (NOT (c <= c))
SELECT id, v FROM t1 WHERE v * 2 <= 11
SELECT b / 3 AS al0, n FROM t2 WHERE n > b
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 28, 'x'), (1, 1, 2, 'el'), (1, 5, 38, 'hw')
SELECT s, k AS al1, k AS al2 FROM t3
COMMIT
BEGIN
SELECT s, k - 5 AS al1 FROM t3
UPDATE t1 SET v = 13, name = name || 'eez' WHERE (id + 4 <= 19) AND (id IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, 3, 'vhj')
UPDATE t3 SET s = 'ozu' WHERE NOT (k + 7 = 42)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k) VALUES (11), (0)
SELECT 24 AS al0 FROM t2 WHERE (NOT (n - 7 <= 15)) OR ((n <> b) OR (b IS NULL))
INSERT INTO t3 (k, s) VALUES (10, 'hxv'), (29, 'qotv'), (17, 'vdrqg')
SELECT v FROM t1 WHERE (('tmzzn' || name = 'w') OR (v <= id)) AND (NOT (name <= name))
UPDATE t2 SET n = n % 2, c = 'q' WHERE NOT (-35 < -30)
UPDATE t1 SET v = v - 8, name = name || 'gsfxh' WHERE ((name = name) OR (name || 't' <> 'xs')) OR ((name <= 'chxb') OR (name >= name))
INSERT INTO t1 (id, v, name) VALUES (34, 0, 'uq')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (-5, -17, 'yb'), (9, 39, 'm')
BEGIN
DELETE FROM t3
SELECT * FROM t1 WHERE id % 3 < -1
DELETE FROM t2
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'fdeuo'), (10, 'ht')
SELECT k FROM t3
SELECT n, -6 FROM t2 WHERE 'fp' < 'oic'
SELECT s, k + 4 FROM t3 WHERE (NOT (s <> 'v')) AND ((k > -36) AND (k * 3 <= -45))
INSERT INTO t1 (id, v, name) VALUES (5, 32, NULL), (36, 2, 'bizx')
COMMIT
SELECT v % -3 AS al0 FROM t1 WHERE NOT (v < -17)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, -46, 'hgcpc'), (9, 24, 'oyfs'), (5, 3, 'uvucd')
SELECT k AS al0, k FROM t3
UPDATE t3 SET s = 'mjj' WHERE (k IS NULL) AND (NOT (k >= k))
INSERT INTO t3 (k, s) VALUES (6, 'bf'), (1, 'gxk'), (3, NULL)
DELETE FROM t3 WHERE NOT (-34 > -30)
SELECT a AS al0 FROM t2 WHERE NOT ('kijo' || c = 'g')
INSERT INTO t3 (k, s) VALUES (26, 'ka'), (11, 'gsv')
INSERT INTO t1 (id, v, name) VALUES (24, -34, 'ksh'), (1, -6, 'dinl')
SELECT * FROM t1 WHERE (NOT ('wrhel' > 'swemv')) OR (NOT (name < name))
INSERT INTO t3 (k, s) VALUES (7, 'shyd')
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 41, 'qe')
COMMIT
BEGIN
DELETE FROM t2 WHERE n IS NULL
UPDATE t3 SET s = s || 'lxgu' WHERE k >= k
SELECT k, k, k / -3 FROM t3 WHERE ((s = s) OR (k > -18)) AND ((k <= 9) OR (k < k))
SELECT a, b FROM t2 WHERE ((b < 40) AND (c IS NOT NULL)) AND (b = n)
UPDATE t1 SET name = name || 'lqzy' WHERE name || 'if' >= 'jp'
SELECT * FROM t2 WHERE b <> -44
INSERT INTO t1 (id, v, name) VALUES (39, -1, 'nupi')
UPDATE t3 SET s = s || 'zlfzl'
INSERT INTO t1 (id, v, name) VALUES (29, -27, 'yjbkx'), (9, 37, 'ccux')
SELECT k / 3 AS al0, s FROM t3 WHERE (NOT (k % 3 >= 43)) OR (k * 3 <> -12)
UPDATE t3 SET s = s || 'iny'
SELECT k AS al0, k + 5 FROM t3 WHERE k * 3 <= 7
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 'pso'), (14, 'c')
SELECT k, s FROM t3 WHERE k <= k
SELECT * FROM t1 WHERE id > v
DELETE FROM t2 WHERE NOT (NOT (c <> 'avq'))
UPDATE t1 SET v = v + 3, name = name || 'cas' WHERE NOT (NOT (name > name))
SELECT k / 7 AS al0, k + 9 AS al1, k AS al2 FROM t3 WHERE ((s <= s) AND (k % 7 > -50)) OR (NOT (k < k))
INSERT INTO t1 (id, v, name) VALUES (4, 15, 'krr'), (15, NULL, 'mr'), (11, 1, 'rzhw')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -19, NULL), (5, 2, -43, 'vzebh'), (5, 4, 28, NULL)
ROLLBACK
BEGIN
DELETE FROM t3 WHERE ((k < k) OR (k * 2 >= -40)) OR ((k > k) AND (s IS NOT NULL))
SELECT k, k - 1 FROM t3
UPDATE t1 SET name = name || 'wsg' WHERE name < name
UPDATE t1 SET v = v - 8, name = 'bxclg' WHERE (v <> 31) AND ((name > name) AND (v - 6 = 35))
ROLLBACK
BEGIN
SELECT k, -39 AS al1, k / -3 FROM t3
DELETE FROM t1
SELECT n, n AS al1 FROM t2
SELECT * FROM t2 WHERE n = b
INSERT INTO t1 (id, v, name) VALUES (8, 27, 'sucpp'), (38, -8, 'zq')
UPDATE t1 SET name = 'jzm'
UPDATE t3 SET s = 'j' WHERE ((s > s) AND (k + 2 = 46)) OR ((k < -3) OR (s >= s))
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 32, 'loce'), (4, 2, 19, NULL), (1, 1, NULL, 'bci')
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (10, 'h'), (0, 'cnly'), (3, NULL)
COMMIT
BEGIN
SELECT id + 4, v % 3 AS al1, name FROM t1 WHERE NOT ((name IS NOT NULL) AND (v >= 37))
UPDATE t1 SET v = v - 1, name = 'rvnkh'
UPDATE t2 SET c = 'g', n = n % 7 WHERE n + 8 > 8
UPDATE t1 SET name = name || 'ynzfs' WHERE name >= name
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (3, 'ht'), (15, 'v'), (19, NULL)
COMMIT
UPDATE t1 SET name = 'zprd', v = 4
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE name = name
INSERT INTO t3 (k) VALUES (8)
SELECT * FROM t2
DELETE FROM t3
COMMIT
BEGIN
DELETE FROM t2
SELECT -43 FROM t1
SELECT n, c FROM t2
SELECT * FROM t3 WHERE NOT (k < -32)
UPDATE t3 SET s = 'hwbxi' WHERE (k <= 12) AND (s = s)
UPDATE t1 SET v = -15, name = 'qwk' WHERE NOT (name >= name)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT v FROM t1 WHERE NOT (v * 2 < 47)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k + 3, k AS al1, k + 8 FROM t3 WHERE NOT (k > k)
INSERT INTO t1 (id, v, name) VALUES (28, -9, 'f')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, NULL), (6, 0, -19, 'ftn')
SELECT s FROM t3 WHERE (NOT (k < -48)) OR (NOT (k + 8 >= 11))
DELETE FROM t1
DELETE FROM t3 WHERE NOT ((k >= k) OR (s > s))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, -39, 'qjokc'), (19, -20, 'vfe'), (40, -35, 'rniy')
SELECT * FROM t3 WHERE k IS NULL
UPDATE t1 SET v = 4 WHERE NOT ((id <> v) AND (name <= name))
SELECT k, k AS al1, k % 7 AS al2 FROM t3 WHERE k - 7 > 7
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE NOT (s >= s)
INSERT INTO t3 (k, s) VALUES (25, 'vrcm'), (5, 'mrrct'), (16, 'bmlsh')
SELECT k, k, k FROM t3
SELECT * FROM t3
COMMIT
INSERT INTO t3 (k, s) VALUES (15, 'fwm'), (20, 'ji'), (12, NULL)
DROP TABLE IF EXISTS t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 35, 'ekauy'), (5, 1, -7, 'k')
INSERT INTO t1 (id, v, name) VALUES (37, 3, 'pjsrp'), (33, -5, NULL)
INSERT INTO t3 (k, s) VALUES (6, 'pvkar'), (23, 'kgrrh')
COMMIT
SELECT k + 7, -12 FROM t3
BEGIN
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT name FROM t1
DELETE FROM t1
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (11, 5, 'm')
SELECT id, v, v AS al2 FROM t1 WHERE (v < id) AND ((name = name) OR (id * 3 <= -27))
UPDATE t2 SET n = n - 5, c = c || 'rjysm'
UPDATE t2 SET c = c || 'exbh', n = n + 9 WHERE (7 <= -14) OR (NOT (c > c))
SELECT * FROM t1 WHERE (id <= 25) AND (name || 'mb' >= 'hirz')
SELECT k AS al0 FROM t3 WHERE ((k >= k) OR (k <> -25)) OR (('ckahe' || s >= 'q') AND (s <> s))
SELECT id / 2 AS al0, id / 2, name FROM t1 WHERE v = id
COMMIT
DELETE FROM t3 WHERE k > k
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 48, 'yy'), (6, 5, -23, 'qhn')
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 29, 'tv'), (0, 3, 14, NULL), (6, 4, 26, 'ue')
INSERT INTO t3 (k, s) VALUES (29, 't')
SELECT v % 7 FROM t1
DELETE FROM t1
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, 47, 'fz'), (6, 2, 13, 'qmnl'), (1, 5, -40, 'wkvi')
SELECT v, id / -3 AS al1 FROM t1 WHERE ((name = name) OR (name IS NOT NULL)) OR (NOT (v % 3 > 22))
INSERT INTO t1 (id, v, name) VALUES (25, 43, 'eu')
COMMIT
BEGIN
