CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
DELETE FROM t2 WHERE n + 8 > -34
UPDATE t1 SET name = 'qivq' WHERE ('k' || name = 'e') OR (name >= name)
INSERT INTO t1 (id, v, name) VALUES (-2, NULL, 'dqn')
SELECT v FROM t1
UPDATE t3 SET s = s || 'pn'
UPDATE t2 SET c = 'fbb', n = n - 8 WHERE ((a + 7 >= -37) OR (n >= 40)) OR ((b % 2 > -50) AND (n + 9 <= 12))
ROLLBACK
BEGIN
SELECT name, name, v FROM t1 WHERE id <> -42
SELECT id AS al0, v + 7 AS al1, id - 7 AS al2 FROM t1 WHERE NOT (name <= name)
UPDATE t1 SET v = v + 5 WHERE (name IS NULL) AND (id = id)
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 34, 'mzvo'), (3, 2, 24, 'u')
SELECT k + 8 AS al0 FROM t3 WHERE (NOT (k % -3 = 14)) OR (k = k)
UPDATE t2 SET n = n - 1 WHERE c <= c
SELECT name FROM t1 WHERE id + 3 > 7
SELECT b, c FROM t2 WHERE c > c
UPDATE t1 SET v = v + 5, name = 'iu'
UPDATE t2 SET c = 'r', n = n + 8 WHERE ((a = b) OR (c = c)) AND (b < a)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (24, 'ltd')
SELECT k, -6 FROM t3 WHERE k = -43
COMMIT
BEGIN
UPDATE t2 SET c = NULL, n = 15 WHERE (a IS NULL) OR (b * 3 > -36)
DELETE FROM t2 WHERE a > n
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -30, NULL), (1, 5, 38, 'wxtd')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (13, 'arnpk'), (21, NULL)
DELETE FROM t2 WHERE n IS NULL
INSERT INTO t3 (k, s) VALUES (15, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (10), (5)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, 35, 'q'), (33, -9, 'c')
UPDATE t2 SET c = c || 'bvab', n = 3
COMMIT
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t2 WHERE NOT ((n <= -46) AND (c >= c))
UPDATE t2 SET n = -16 WHERE n <= a
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET c = 'pk' WHERE (NOT (c IS NULL)) AND (NOT (n - 9 > -2))
SELECT s, k / 3, s FROM t3 WHERE k > k
COMMIT
SELECT * FROM t1 WHERE NOT ((v > v) AND (v + 2 <> -10))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v - 2 AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (12, 12, 'zskca')
UPDATE t3 SET s = s || 'if' WHERE (k > k) AND ((k >= 25) OR (k + 1 < 32))
SELECT name, id / 2 AS al1 FROM t1 WHERE 'hnkg' <= 'g'
UPDATE t1 SET v = v % 7, name = name || 'ihbe'
INSERT INTO t3 (k, s) VALUES (22, 'lcifj'), (3, 'cr'), (9, 'xb')
SELECT id FROM t1 WHERE NOT (NOT ('jqw' <= 'amay'))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'dwz'), (4, 0, 9, 'cdnpl'), (2, 5, 13, 'czpmt')
UPDATE t2 SET c = 'shy', n = 29 WHERE c < c
INSERT INTO t1 (id, v, name) VALUES (-2, 7, 'i'), (10, -1, 'yvwki')
UPDATE t3 SET s = s || 'hp' WHERE ((k + 5 < -39) AND (s >= s)) OR (k >= 7)
ROLLBACK
SELECT * FROM t1 WHERE (name < name) AND (id = id)
BEGIN
SELECT v, name FROM t1 WHERE name > 'sylc'
UPDATE t3 SET s = s || 'i' WHERE NOT (k - 9 <= -27)
SELECT b FROM t2
SELECT k, k / -3, k FROM t3 WHERE NOT ((s IS NULL) AND (k IS NOT NULL))
SELECT * FROM t2 WHERE b >= -26
SELECT v % -3 FROM t1 WHERE (v = v) OR ((v * 2 <> -4) OR (-41 <> -36))
SELECT n % 2 AS al0 FROM t2
SELECT v AS al0 FROM t1 WHERE (id < id) OR ((name = name) AND (id >= 33))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (35, NULL, 'hnapk'), (37, -5, 'eymq')
SELECT c, c FROM t2 WHERE NOT ((b <= 34) OR (a - 7 = -27))
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 3, 'chuxr'), (0, 1, -28, 'worm'), (1, 1, 34, 'i')
SELECT * FROM t2 WHERE b - 7 > 13
SELECT * FROM t2 WHERE c <> c
INSERT INTO t1 (id, v, name) VALUES (-3, -32, 'eope'), (30, NULL, 'u'), (2, 19, 'csh')
SELECT k FROM t3 WHERE k >= 7
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (38, -37, 'gbk'), (38, -14, 'fih'), (36, -26, 'pi')
INSERT INTO t1 (id, v, name) VALUES (-2, 38, 'b'), (20, -20, 'qjddw')
UPDATE t2 SET c = c || 'bnpia' WHERE a * 3 <= -17
SELECT id + 1, id - 3 FROM t1
SELECT a FROM t2 WHERE NOT ((b <> -12) OR (a IS NULL))
DELETE FROM t2
SELECT a AS al0, a FROM t2 WHERE (('nn' || c = 'zwjrg') OR (n = -4)) OR ('sixu' || c > 'qxdkz')
INSERT INTO t3 (k, s) VALUES (22, 'nc')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
BEGIN
SELECT * FROM t2 WHERE c IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'axftp'), (0, 5, 18, 'mio'), (5, 6, 8, 'lxfv')
SELECT n FROM t2 WHERE NOT (NOT (c IS NULL))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t3 (k, s) VALUES (9, 'gqv'), (1, 'koopa')
UPDATE t1 SET name = name || 'thf'
INSERT INTO t3 (k) VALUES (2)
UPDATE t2 SET c = 'j', n = n % 3 WHERE b % 2 < -43
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE id IS NOT NULL
INSERT INTO t3 (k, s) VALUES (17, 'c')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET name = name || 'vvrxm', v = 46 WHERE name >= name
SELECT k + 2 FROM t3 WHERE (k >= k) AND ((k * 3 >= -18) AND (k + 4 >= 18))
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 1, 'bkdba'), (0, 6, -3, 'szgvw'), (3, 4, 46, 'ld')
SELECT k + 6 AS al0, k + 4, s FROM t3
UPDATE t3 SET s = s || 'p'
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (11, 32, 'cfqhu')
DELETE FROM t3 WHERE 47 >= -15
INSERT INTO t1 (id, v, name) VALUES (-5, 12, NULL), (2, -34, 'ahud'), (37, -32, 'ekfqd')
UPDATE t2 SET n = 21, c = c || 'pb' WHERE NOT (b + 1 = -21)
DELETE FROM t3 WHERE NOT (k < -50)
INSERT INTO t3 (k, s) VALUES (13, NULL)
INSERT INTO t3 (k, s) VALUES (20, 'vckok'), (16, 'gri')
INSERT INTO t3 (k, s) VALUES (9, 'v')
INSERT INTO t3 (k, s) VALUES (3, 'xkfi'), (16, 'eurpc')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, 44, 'ytjb')
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 28, 'cwhon'), (6, 2, 32, 'efme'), (0, 0, -25, 'gz')
SELECT k, k FROM t3 WHERE k * 3 <> -31
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET c = c || 'zj', n = n - 6 WHERE ((c <= 'bekf') AND (a > n)) AND ((c IS NULL) AND (a % 7 > 19))
SELECT v - 9 AS al0, v AS al1 FROM t1 WHERE NOT (NOT (name <= name))
UPDATE t1 SET v = v - 1 WHERE NOT ((name IS NULL) OR (name > name))
SELECT k, 41, k FROM t3 WHERE (NOT (k < k)) OR (k <= k)
INSERT INTO t1 (id, v, name) VALUES (16, -7, 'm'), (29, 21, 'km'), (30, -13, 'vpfsx')
INSERT INTO t3 (k) VALUES (1), (24), (29)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 'opev')
UPDATE t1 SET v = 46, name = name || 'bzccd' WHERE (v > 19) AND (id >= -34)
SELECT b / 7, c, n FROM t2
INSERT INTO t3 (k, s) VALUES (11, NULL), (27, 'r')
SELECT k, k FROM t3
UPDATE t1 SET name = NULL, v = v - 8 WHERE (v IS NULL) AND ('zz' < 'u')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (7, NULL), (6, 'gx')
COMMIT
UPDATE t3 SET s = 'zxgi'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE id IS NULL
SELECT name, v % 2 FROM t1
UPDATE t3 SET s = 'xd'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1
UPDATE t2 SET c = 'eqa', n = n - 1 WHERE n < a
SELECT name, v AS al1, id FROM t1 WHERE (2 <> -4) AND (NOT (name IS NULL))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (26, 21, 'h')
BEGIN
UPDATE t2 SET n = n + 9 WHERE (b IS NOT NULL) AND ((c <> 'wv') AND (c IS NOT NULL))
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (25, 'jjn')
INSERT INTO t3 (k, s) VALUES (28, 'bvcqj'), (12, 'zdp')
SELECT -47 AS al0, v % 3 AS al1 FROM t1 WHERE ((name > name) AND (name <= 'z')) AND ((v % 3 > 46) OR (name = name))
INSERT INTO t1 (id, v, name) VALUES (19, -19, 'ai'), (24, 10, 'isc'), (17, 23, 'crsgg')
SELECT id, v % 3 AS al1, v + 2 FROM t1 WHERE NOT (id <> -13)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (6, 41, 'ob'), (33, 3, NULL), (4, -27, 'dfla')
INSERT INTO t1 (id, v, name) VALUES (26, 24, NULL), (5, -23, 'bj'), (34, -6, 'ck')
DELETE FROM t2 WHERE ((c > c) AND (a >= 49)) OR (c || 'xgabh' > 'q')
SELECT k + 1 AS al0, k AS al1, k FROM t3 WHERE NOT (s IS NULL)
UPDATE t1 SET v = -29
SELECT * FROM t3 WHERE (k + 2 <> -26) AND (k > -38)
SELECT name, name FROM t1 WHERE NOT ('knmj' || name <= 'qwd')
COMMIT
BEGIN
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'cvtvv')
UPDATE t1 SET name = name || 'vjmgt', v = v + 6
SELECT name, v FROM t1
UPDATE t1 SET v = v % -3
UPDATE t2 SET n = n - 2 WHERE c <> c
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'st'), (6, 5, 32, NULL), (6, 0, NULL, 'klvpi')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n + 1 FROM t2 WHERE (b >= a) OR ((n + 6 < -38) AND (a % 7 = -49))
SELECT id, name FROM t1 WHERE (name IS NOT NULL) AND (NOT (v - 1 > 46))
COMMIT
SELECT * FROM t3 WHERE NOT (s > s)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DROP TABLE IF EXISTS t3
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (7, 'nbek'), (4, NULL)
UPDATE t2 SET c = c || 'au', n = n - 2
COMMIT
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (11, 'ee'), (29, 'btzy')
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 0, NULL), (1, 2, -37, 'mc'), (4, 1, -38, 'bpe')
UPDATE t1 SET v = -41 WHERE (NOT (name <= name)) OR ((name < name) AND (name IS NULL))
SELECT a FROM t2 WHERE c <> c
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 39, 'z'), (0, 0, -48, NULL)
DELETE FROM t1
SELECT v, id + 6 FROM t1 WHERE NOT (NOT ('vv' = 'mni'))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (20, 20, 'u'), (23, NULL, 'mocke')
BEGIN
DELETE FROM t3 WHERE NOT (k >= 18)
COMMIT
BEGIN
SELECT b, n AS al1, b FROM t2 WHERE (b IS NOT NULL) AND ((c <= c) AND (a < b))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DROP TABLE IF EXISTS t3
INSERT INTO t3 (k, s) VALUES (18, 's'), (22, 'ob')
SELECT n, b, n FROM t2
UPDATE t2 SET c = 'nkzl', n = 47 WHERE NOT (NOT (c || 'eitl' <= 'ksnsk'))
SELECT name FROM t1 WHERE ((name = name) AND (name < name)) AND (v > id)
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (-4, NULL, 'zx')
UPDATE t3 SET s = s || 'opwb' WHERE k = -39
UPDATE t2 SET c = 'xm', n = n - 3 WHERE b % 2 = 4
UPDATE t1 SET v = v % -3 WHERE id >= 24
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, -45, 'hlok'), (-3, -43, NULL)
DROP TABLE IF EXISTS t1
DELETE FROM t1 WHERE (id + 4 <= -15) AND (id < v)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (24, 36, NULL)
SELECT k, s, k FROM t3 WHERE k + 4 = 18
SELECT n, n FROM t2
SELECT v - 4 AS al0 FROM t1
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'qkm')
UPDATE t1 SET v = v + 7 WHERE NOT (NOT (name <= name))
UPDATE t1 SET name = name || 'pgkdc', v = v + 9
INSERT INTO t1 (id, v, name) VALUES (26, 5, NULL)
UPDATE t1 SET name = 'os', v = v - 9
DELETE FROM t2
SELECT k AS al0 FROM t3 WHERE (s = s) OR (s >= 'eljlp')
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE ('zosu' <> 'pxsh') AND (k < 41)
UPDATE t3 SET s = 'q' WHERE k * 3 = -39
INSERT INTO t3 (k, s) VALUES (28, 'drd'), (30, 'eh')
SELECT * FROM t3 WHERE (k - 2 <> 19) OR ((s < s) AND (s <> s))
INSERT INTO t3 (k, s) VALUES (18, 'oe'), (1, 'bxw')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT n - 2 AS al0, b + 1 FROM t2 WHERE (c < c) OR (b IS NULL)
UPDATE t1 SET name = 'd', v = 39
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n % 2, c = c || 'rf'
UPDATE t1 SET name = name || 'pi', v = 18 WHERE ((name = name) OR ('kvmi' = 'uqqp')) AND ((name IS NULL) OR (name IS NULL))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (13, 'eodr'), (21, 'hi')
SELECT * FROM t2 WHERE NOT (b * 3 >= 26)
SELECT * FROM t1 WHERE name || 'ixm' > 'x'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DROP TABLE IF EXISTS t3
SELECT * FROM t1 WHERE (v <= 30) OR ((v IS NOT NULL) OR (name IS NOT NULL))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (3), (14), (18)
DROP TABLE t3
SELECT v, v AS al1, name FROM t1 WHERE (name IS NULL) OR (id <> id)
UPDATE t3 SET s = 'ddls' WHERE k % 7 <= -49
DELETE FROM t3
SELECT name, v + 2 AS al1, id FROM t1
SELECT s FROM t3 WHERE NOT ('xrbuv' || s >= 'wwlw')
UPDATE t1 SET name = NULL
COMMIT
BEGIN
DELETE FROM t2 WHERE a <> a
INSERT INTO t1 (id, v, name) VALUES (11, -49, 'ngky'), (10, 21, 'snksh'), (3, -22, 'mzbzj')
SELECT name, name, id % 3 AS al2 FROM t1 WHERE v * 2 <> -27
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -17, 'k'), (5, 3, -33, 'bzbbd')
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -29, 'abp'), (2, 3, -39, 'b'), (1, 5, -22, NULL)
SELECT * FROM t1 WHERE 'nbgje' || name <= 'lkk'
SELECT * FROM t3
SELECT * FROM t1
INSERT INTO t3 (k) VALUES (27)
UPDATE t2 SET n = n + 4, c = c || 'efol'
ROLLBACK
SELECT id % 3 AS al0, name FROM t1 WHERE NOT ((name <= name) OR (name IS NOT NULL))
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'wpyld' WHERE v - 3 >= 11
SELECT name FROM t1 WHERE v < id
UPDATE t1 SET name = 'g', v = v - 2 WHERE name IS NOT NULL
SELECT k + 5, k AS al1 FROM t3 WHERE 42 < -5
UPDATE t3 SET s = 'xzetr' WHERE NOT (k % 2 <> -13)
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 29, 'sgjz')
DELETE FROM t2
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT s, 11, s FROM t3 WHERE (NOT (s <= 'v')) OR (k % -3 = 4)
SELECT * FROM t2 WHERE (n * 3 > 34) AND (n * 3 < 31)
INSERT INTO t3 (k, s) VALUES (16, 'e'), (1, 'db'), (12, 'uvnva')
SELECT a + 5 AS al0, a, a FROM t2 WHERE NOT ((c <> c) AND (n IS NOT NULL))
SELECT * FROM t2 WHERE (b + 9 >= -20) AND ((a > b) OR ('lpznj' || c >= 'mxx'))
UPDATE t2 SET c = 'lqlib', n = n + 2 WHERE NOT ((a <= b) OR (a <= -27))
ROLLBACK
SELECT name FROM t1 WHERE name <= name
BEGIN
DELETE FROM t2 WHERE c || 'wcb' >= 'fxj'
SELECT * FROM t2 WHERE n > -23
SELECT b AS al0, c FROM t2 WHERE ((n <> 46) OR (c || 'rh' >= 'b')) AND ((a IS NOT NULL) AND (a IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (0, NULL), (29, 'yql')
SELECT id + 4 AS al0, id, name FROM t1
SELECT id + 9 AS al0, v FROM t1
COMMIT
BEGIN
DELETE FROM t1
UPDATE t1 SET v = v - 7, name = 'poij' WHERE ((name < name) AND (id + 2 < 47)) AND (name > name)
INSERT INTO t1 (id, v, name) VALUES (3, -2, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -15, 'kq'), (5, 2, -37, 'w'), (3, 3, NULL, 'hwk')
INSERT INTO t3 (k, s) VALUES (0, 'renig'), (24, NULL), (27, 'a')
INSERT INTO t1 (id, v, name) VALUES (3, -11, 'bfewq'), (37, -20, 'dwds')
ROLLBACK
BEGIN
SELECT 25 AS al0, s, k FROM t3 WHERE s <> 'zjp'
SELECT k, k + 3, s FROM t3 WHERE (NOT (k > k)) AND (k <> k)
DELETE FROM t1 WHERE (id < -25) AND (name < name)
SELECT id, id, v FROM t1 WHERE (name <= name) AND (name IS NULL)
UPDATE t2 SET n = n + 2, c = 'wm' WHERE NOT (a + 6 <= -22)
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -11, 'nqivj'), (3, 1, 31, NULL)
INSERT INTO t1 (id, v, name) VALUES (-5, NULL, 'mbld'), (2, -32, NULL), (3, -26, 'hvzg')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 12, 'eads')
DELETE FROM t2 WHERE c IS NOT NULL
SELECT * FROM t1 WHERE NOT ((id IS NULL) AND (-35 <= 23))
UPDATE t3 SET s = 'l' WHERE k IS NOT NULL
UPDATE t2 SET c = 'wqpji', n = n + 3 WHERE c >= c
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (21, 'g'), (3, 'jmp')
INSERT INTO t3 (k, s) VALUES (23, 'ibvja'), (17, 'dwo'), (12, 'i')
COMMIT
SELECT id, v FROM t1 WHERE NOT (name <> 'qkvj')
INSERT INTO t1 (id, v, name) VALUES (15, -10, 'wd'), (15, NULL, 'b')
BEGIN
SELECT 37 AS al0, n % -3 AS al1 FROM t2
DELETE FROM t1 WHERE 'ycwwg' || name < 'vnkc'
DROP TABLE t3
SELECT 45 FROM t2 WHERE ('uozr' || c < 'iszp') OR (c > c)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v - 6, name = name || 'wxn'
SELECT * FROM t2 WHERE NOT (c <= 'otexl')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v AS al0 FROM t1 WHERE v + 1 < 0
DELETE FROM t3 WHERE k % 3 = -34
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 0, NULL), (2, 2, 10, 'tomd')
DROP TABLE t1
COMMIT
BEGIN
SELECT v, name, v FROM t1 WHERE name IS NULL
INSERT INTO t3 (k) VALUES (30)
INSERT INTO t3 (k) VALUES (7), (5), (21)
INSERT INTO t1 (id, v, name) VALUES (32, 45, NULL), (36, -13, 'vppe')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (7), (12)
UPDATE t1 SET name = 'vg' WHERE ((v % -3 <= 6) OR (name <> name)) OR (NOT (id <> 36))
INSERT INTO t3 (k, s) VALUES (8, 'biba'), (3, 'm')
INSERT INTO t3 (k) VALUES (8), (21), (23)
SELECT c, a - 3 AS al1 FROM t2
SELECT id FROM t1
COMMIT
INSERT INTO t3 (k, s) VALUES (5, 'o'), (22, 'o'), (24, 'oka')
BEGIN
SELECT * FROM t3 WHERE k = -43
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT c, n, n FROM t2 WHERE NOT (b >= -47)
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'sn')
UPDATE t3 SET s = s || 'qpxv' WHERE k >= -36
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 48, 'd'), (3, 0, -36, 'dzdj')
SELECT k FROM t3
UPDATE t2 SET c = c || 'iv', n = -36 WHERE NOT ((n + 5 >= 4) OR (c < c))
UPDATE t1 SET v = v - 9, name = name || 'wpf'
INSERT INTO t1 (id, v, name) VALUES (3, -37, 'ygb'), (38, NULL, 'efoa'), (7, 19, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -50, 'vcp'), (1, 2, 5, 'wzrrv')
DELETE FROM t2 WHERE a = a
DELETE FROM t1 WHERE (name <> name) OR (name || 'cc' < 'rwfm')
INSERT INTO t1 (id, v, name) VALUES (27, -43, 'hotb'), (40, 18, NULL), (37, -4, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 'a')
INSERT INTO t1 (id, v, name) VALUES (15, -11, 'hvbh'), (33, -42, 'cdka'), (9, 34, 'zzqs')
UPDATE t1 SET v = v - 9, name = 'ctjf' WHERE NOT ((name <= name) AND (44 >= 21))
SELECT * FROM t3 WHERE -7 < -35
SELECT k AS al0 FROM t3
INSERT INTO t3 (k) VALUES (29), (17), (2)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 15, 'rvg'), (3, 1, -49, 'yl')
SELECT v % 3 AS al0, id + 5 FROM t1 WHERE NOT (id >= v)
INSERT INTO t3 (k) VALUES (5)
INSERT INTO t3 (k, s) VALUES (14, 'rl')
DELETE FROM t3 WHERE 'qayk' || s <> 's'
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 23, 'vb'), (3, 0, NULL, 'su'), (0, 4, -27, 'rl')
BEGIN
INSERT INTO t3 (k) VALUES (12)
SELECT k, k / 3, k % 3 AS al2 FROM t3
INSERT INTO t1 (id, v, name) VALUES (22, 30, 'xgelm')
SELECT k, k, 21 AS al2 FROM t3
SELECT * FROM t1
SELECT id + 3, v, v AS al2 FROM t1
SELECT v AS al0, id, name FROM t1
DELETE FROM t1 WHERE (NOT (name = name)) AND ((v <> -23) OR (v + 6 > -36))
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (-2, 4, 'pgila'), (12, -32, 'qhmh')
DELETE FROM t1 WHERE v <> 44
ROLLBACK
SELECT id, v - 8 FROM t1 WHERE NOT (v + 8 < -25)
DELETE FROM t3 WHERE k <> k
INSERT INTO t1 (id, v, name) VALUES (13, 30, 'yxzqx')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE a - 6 <> -10
SELECT c, b + 9 FROM t2
UPDATE t1 SET v = -46, name = name || 'xugr' WHERE (id > v) OR ((name >= name) OR (v > id))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'ybcg'), (4, 4, 45, NULL)
UPDATE t3 SET s = s || 'ksal' WHERE NOT ((k > k) OR (s <= s))
SELECT v AS al0 FROM t1 WHERE id + 8 <= -33
SELECT n - 1, c, c FROM t2 WHERE NOT ((c IS NOT NULL) AND (c <> c))
SELECT k, s, k FROM t3
INSERT INTO t1 (id, v, name) VALUES (24, -25, 'tmjyn')
COMMIT
BEGIN
SELECT k AS al0, k AS al1 FROM t3
SELECT id, v + 5 FROM t1
UPDATE t1 SET v = v % 7
SELECT v - 2 AS al0 FROM t1
COMMIT
DELETE FROM t2 WHERE (c IS NOT NULL) AND (c < c)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT name, name FROM t1 WHERE NOT (name < name)
DELETE FROM t1 WHERE ((name >= 'crr') OR (v <> v)) OR ((v * 3 < -44) OR (v - 9 < 32))
DELETE FROM t1 WHERE (v + 2 > -39) AND (v >= 43)
UPDATE t1 SET v = v - 3, name = 'k' WHERE v = v
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 4, NULL), (6, 2, 1, 'tx')
INSERT INTO t3 (k, s) VALUES (8, 'nv'), (24, 'f')
INSERT INTO t3 (k) VALUES (25), (7)
SELECT * FROM t2 WHERE (b IS NULL) OR ((a IS NULL) AND (a > 47))
SELECT * FROM t2 WHERE NOT (NOT (c < c))
COMMIT
BEGIN
UPDATE t2 SET n = n + 3 WHERE (NOT (c <> c)) OR (c > c)
DELETE FROM t2
UPDATE t2 SET n = n - 5
UPDATE t2 SET n = n % -3 WHERE (a < 41) OR (c = 'cqcwp')
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 46, 'jl')
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 44, 'fv'), (2, 4, 44, 'v'), (0, 4, 38, NULL)
INSERT INTO t1 (id, v, name) VALUES (36, -27, 'eeqqy')
SELECT * FROM t3 WHERE s = s
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -11, 'fiky'), (6, 3, -16, 'tdykc'), (4, 5, -18, 'a')
INSERT INTO t3 (k, s) VALUES (22, 'hvus')
SELECT b AS al0 FROM t2 WHERE (NOT (c > 'p')) AND (c > c)
SELECT -16, b AS al1, n + 4 AS al2 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT v + 1, v FROM t1
SELECT k % -3 FROM t3 WHERE (s IS NOT NULL) OR (32 > 12)
SELECT k % -3 FROM t3 WHERE NOT (s >= s)
DELETE FROM t2 WHERE c = c
INSERT INTO t3 (k, s) VALUES (5, 'agdu')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -29, 'r'), (4, 3, -21, 'w')
DELETE FROM t3
DROP TABLE IF EXISTS t3
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -6, 't'), (2, 6, -38, 'bsn')
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name, id % -3 AS al1 FROM t1 WHERE NOT (id <> id)
INSERT INTO t1 (id, v, name) VALUES (11, -15, 'efdv'), (33, -15, 'ivjes'), (-3, NULL, NULL)
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (27, -42, NULL), (25, 42, 'mzy')
SELECT * FROM t1 WHERE (v IS NOT NULL) AND ((v <> 39) OR (name IS NOT NULL))
SELECT k + 2 FROM t3 WHERE ((k < k) AND (s = s)) OR (NOT (k * 2 >= 21))
SELECT id, name FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -40, 've'), (1, 0, 23, 'kozm')
ROLLBACK
UPDATE t3 SET s = 'u' WHERE k <> k
BEGIN
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (-2, 3, 'bvjrh'), (7, 12, 'xu'), (13, 28, 'zefg')
UPDATE t2 SET n = n + 9, c = c || 'tfi' WHERE ((c IS NOT NULL) AND (c IS NULL)) OR ((c <> 'wvi') OR (c <> c))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'dfd' WHERE (v < v) OR (name = name)
DELETE FROM t3 WHERE ((k = k) AND (k >= 21)) OR (s <= s)
SELECT v - 6 AS al0, id, id FROM t1 WHERE name >= name
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 41, 'ksp')
SELECT b, c, b / 2 AS al2 FROM t2 WHERE (b < a) OR ((a <> 41) OR (n <= 13))
INSERT INTO t1 (id, v, name) VALUES (16, NULL, 'x')
SELECT name, name FROM t1 WHERE id <> -35
INSERT INTO t3 (k) VALUES (14), (0)
COMMIT
BEGIN
UPDATE t3 SET s = s || 'oot' WHERE (NOT (k = k)) AND ((k <> k) OR (s < 'xym'))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t1 WHERE id IS NOT NULL
DELETE FROM t2 WHERE c IS NULL
UPDATE t2 SET n = n - 1, c = c || 'uh' WHERE ((n < -18) AND ('lt' || c <= 'qq')) OR (a IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -1, 'jgdb')
SELECT * FROM t2
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t2 SET c = 'jswgv', n = n - 9 WHERE a <> b
INSERT INTO t3 (k, s) VALUES (21, NULL), (12, 'hamu')
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'dhci')
UPDATE t1 SET name = name || 'yzsty', v = v - 7 WHERE ((id < v) AND (name IS NULL)) AND (v >= v)
COMMIT
BEGIN
DELETE FROM t1 WHERE v > v
INSERT INTO t1 (id, v, name) VALUES (7, 1, 'x')
UPDATE t2 SET n = n + 7 WHERE NOT (c IS NULL)
INSERT INTO t1 (id, v, name) VALUES (40, 42, 'ajfns')
UPDATE t3 SET s = s || 'lp' WHERE ((s <> 'oj') OR (s IS NOT NULL)) OR (k - 9 <= -36)
UPDATE t1 SET v = -11
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (29, 'dcbz'), (9, 'rz')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 33, 'n')
SELECT n FROM t2 WHERE ((b < n) AND (c <= c)) AND ((n < 46) AND (a IS NOT NULL))
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 36, 'iodnt'), (3, 4, 36, 've')
DELETE FROM t3 WHERE k <> 35
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -20, 'egx')
SELECT v, id FROM t1 WHERE id IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -10, 'lflr')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -3, 'v')
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 'jefc'), (26, 'kpzzi')
UPDATE t1 SET name = name || 'nl', v = v % 3
INSERT INTO t3 (k, s) VALUES (20, 'zee'), (0, NULL), (19, 'h')
SELECT c, b + 6 AS al1, a % 3 AS al2 FROM t2 WHERE NOT (NOT (c <> c))
SELECT * FROM t3 WHERE NOT ((k * 2 <= 2) OR (k - 6 >= 23))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 28, 'rycr'), (1, 1, -32, 'xqczz')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -43, 'ojg'), (6, 3, 32, 'gnoca')
DELETE FROM t2 WHERE b IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (24, 'bws')
UPDATE t3 SET s = 'irm' WHERE k + 1 <> -34
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 40, 'th'), (0, 1, -3, 'bjw'), (2, 2, 44, NULL)
SELECT s FROM t3 WHERE s = s
INSERT INTO t1 (id, v, name) VALUES (39, 32, 'ib')
SELECT id + 8 AS al0 FROM t1 WHERE v > v
DELETE FROM t3 WHERE NOT (k + 1 < 35)
INSERT INTO t3 (k, s) VALUES (14, 'fob'), (29, 'z'), (25, 'ivbc')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE k + 8 <> 7
DELETE FROM t3 WHERE (NOT (s = s)) OR (k > 6)
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (17, 46, 'gq'), (22, 39, 'gcskw'), (16, -20, 'vlrao')
BEGIN
DELETE FROM t1 WHERE name IS NULL
SELECT k, k / 7 AS al1, k + 4 FROM t3 WHERE (('j' < 'vu') AND (s IS NOT NULL)) AND (NOT (s < s))
UPDATE t1 SET name = 'xs', v = v % -3 WHERE ((name >= 'cruxn') OR (v <> id)) AND (name IS NULL)
INSERT INTO t1 (id, v, name) VALUES (19, NULL, 'q'), (-1, -47, 'eslcp'), (36, -43, NULL)
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (18, NULL, 'hh'), (26, NULL, 'qagg')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 35, 'jybwz'), (5, 3, -35, 'gq')
UPDATE t2 SET n = n + 6 WHERE (b + 7 >= -15) AND ((b + 9 <= 16) AND (n = a))
UPDATE t1 SET v = v - 1, name = 'nex' WHERE name || 'ajajc' < 'i'
COMMIT
BEGIN
UPDATE t2 SET c = c || 'epo' WHERE b - 1 < -43
UPDATE t3 SET s = 'pbqh' WHERE k = k
DELETE FROM t2 WHERE ((n + 3 <= -37) AND (a = a)) AND ((n IS NULL) AND (c || 'l' >= 'zcmt'))
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, NULL, 'elco'), (1, 2, 11, 'udd')
SELECT c, b AS al1 FROM t2 WHERE 'dhwi' || c > 'fdvsa'
DROP TABLE IF EXISTS t3
INSERT INTO t1 (id, v, name) VALUES (21, 42, 'b'), (-2, 44, 'i'), (30, -19, 'uw')
DELETE FROM t2
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -18, 'jjfc')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t2 WHERE ((n + 5 = 24) AND (a <> n)) AND ('d' || c < 'bm')
INSERT INTO t3 (k, s) VALUES (4, 'r'), (5, NULL), (27, 'yrvzg')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (6), (11), (25)
DROP TABLE IF EXISTS t3
INSERT INTO t3 (k, s) VALUES (28, 'inebe'), (7, 'a')
INSERT INTO t1 (id, v, name) VALUES (3, NULL, NULL), (-3, 28, 'jvfub'), (5, 8, 'iptl')
SELECT k + 3 AS al0 FROM t3 WHERE ('kc' || s >= 'ycvht') OR (s > s)
DELETE FROM t1
UPDATE t3 SET s = 'rf' WHERE NOT (s IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -49, 'wrxjh'), (6, 0, 32, 'oks')
DELETE FROM t3 WHERE (('uzng' <> 'llz') AND ('zbpzs' || s = 'cm')) AND (s IS NOT NULL)
SELECT * FROM t1 WHERE 'juw' >= 'x'
INSERT INTO t1 (id, v, name) VALUES (-4, 13, 'hojce'), (7, -32, 'ui')
COMMIT
DELETE FROM t3 WHERE (s < s) AND ('ccvo' || s <= 'gobs')
BEGIN
SELECT k / 2, k, s FROM t3 WHERE k <> 3
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -5, 'alo'), (1, 3, -27, NULL), (0, 2, 42, NULL)
UPDATE t3 SET s = s || 'qufl' WHERE -42 < 27
DROP TABLE t3
UPDATE t2 SET n = n + 5
UPDATE t3 SET s = s || 'mjzpp' WHERE NOT (k * 3 >= -28)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'yot'), (27, 'ce'), (6, 'es')
UPDATE t3 SET s = s || 'm' WHERE (s > s) OR (s < s)
INSERT INTO t3 (k) VALUES (9), (7)
SELECT name FROM t1
UPDATE t1 SET v = v % 2 WHERE v IS NULL
UPDATE t2 SET n = 44 WHERE c IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, NULL)
ROLLBACK
BEGIN
UPDATE t3 SET s = 'gt' WHERE k + 2 = 10
INSERT INTO t1 (id, v, name) VALUES (10, 40, 'uv')
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (36, 46, NULL), (28, -48, 'fr')
COMMIT
BEGIN
UPDATE t2 SET c = 'xiw', n = n + 4
SELECT id, name, 14 FROM t1 WHERE id >= id
DELETE FROM t3 WHERE NOT (k + 4 >= -27)
SELECT * FROM t1 WHERE 'oheb' <= 'ig'
UPDATE t1 SET name = 'g' WHERE ((id + 1 = -2) OR (name > name)) AND ('m' || name <= 'wa')
DELETE FROM t3
SELECT * FROM t3 WHERE k - 7 <= 43
UPDATE t1 SET name = name || 'b', v = v + 6 WHERE v = 24
SELECT * FROM t3 WHERE s || 'fluy' < 'awuta'
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -21, 'gp'), (1, 6, -4, 'zhxs'), (3, 1, -38, 'w')
UPDATE t2 SET n = n + 5 WHERE b > -1
COMMIT
SELECT v + 3 AS al0, v + 7 AS al1, v + 5 FROM t1 WHERE NOT (v < -30)
SELECT b + 1, n FROM t2 WHERE a <= -21
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
DELETE FROM t2 WHERE a IS NOT NULL
DELETE FROM t1
UPDATE t2 SET c = c || 'iy' WHERE ('hwdk' <= 'y') OR (b % 2 >= -7)
SELECT a FROM t2 WHERE NOT (b >= -16)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1 WHERE v IS NULL
UPDATE t1 SET name = 'v'
UPDATE t2 SET n = n % -3, c = c || 'agf' WHERE ((a - 1 = -28) OR (n >= -25)) OR (NOT (b IS NULL))
DELETE FROM t3
SELECT v, id AS al1, name FROM t1 WHERE (v * 2 <= 24) OR ((name IS NULL) OR (name IS NULL))
UPDATE t2 SET c = c || 'aueu' WHERE (c = c) OR ((a + 5 < -28) AND (-26 > 19))
INSERT INTO t1 (id, v, name) VALUES (19, -21, 'vdym'), (12, -35, 'xzzup'), (9, -44, 'zqji')
UPDATE t2 SET n = n + 3, c = 'tfimq' WHERE c <> c
INSERT INTO t1 (id, v, name) VALUES (25, -28, 'yfnj'), (24, 35, 'b'), (4, -44, 'hhog')
ROLLBACK
BEGIN
SELECT b % 7, b, a FROM t2 WHERE (n <= -13) OR ((a <= a) OR (b >= b))
COMMIT
SELECT c FROM t2 WHERE NOT (('te' = 'aeya') OR (c || 'i' <= 'pguck'))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, -18, 'bdu'), (5, 22, 'ao')
DELETE FROM t2 WHERE (n - 4 >= 7) AND ((c > c) OR (b + 8 <= -38))
SELECT k, k, k - 4 FROM t3 WHERE s <= s
SELECT * FROM t2 WHERE c = c
UPDATE t3 SET s = 'ubkn' WHERE (NOT (k IS NULL)) AND ((k >= -16) OR (k IS NULL))
INSERT INTO t3 (k, s) VALUES (9, 'to'), (15, 'gfdyd')
SELECT * FROM t3 WHERE k <= k
COMMIT
BEGIN
UPDATE t2 SET n = -15, c = 'lyw' WHERE a + 1 = 28
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 0, 'njrx'), (4, 0, 20, 'ldhqt')
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 3, 'ob'), (0, 1, -14, 'hvr')
DELETE FROM t2 WHERE ((n + 8 <= -27) AND (c IS NOT NULL)) AND (c > 'nt')
COMMIT
BEGIN
UPDATE t3 SET s = s || 'dcz' WHERE k + 8 < 42
DELETE FROM t1
SELECT c, b, 16 AS al2 FROM t2 WHERE c >= 'wmdc'
SELECT a - 8 AS al0, a, c FROM t2 WHERE ((c > c) OR (-40 < 40)) AND (b >= 2)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a AS al0 FROM t2 WHERE NOT (c = c)
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -17, 'mngrb'), (5, 0, -37, 'qcmgo')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t1 SET name = 'stt' WHERE name || 'zwt' > 'gbm'
SELECT * FROM t2 WHERE n >= a
INSERT INTO t1 (id, v, name) VALUES (31, 0, 'e')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE name || 'ypziq' <> 'rj'
COMMIT
BEGIN
SELECT * FROM t1 WHERE NOT ((v >= 48) OR (name <> name))
SELECT * FROM t2 WHERE c || 'sell' < 'lnofz'
UPDATE t3 SET s = s || 'wchbe' WHERE NOT (k >= 45)
UPDATE t3 SET s = 'ogz'
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 19, 'aub')
UPDATE t1 SET name = name || 'nprqd' WHERE (v + 1 < -45) OR ('py' > 'idqlh')
INSERT INTO t1 (id, v, name) VALUES (0, 33, 'g')
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET name = 'aouq', v = 39 WHERE (NOT (name = name)) OR (v <> id)
UPDATE t2 SET n = n + 2 WHERE b * 2 <> 15
SELECT k AS al0, k + 5 FROM t3 WHERE NOT (k <> 36)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, 16, NULL)
SELECT * FROM t2 WHERE (c <= 'x') OR ((c || 'a' >= 'fir') OR ('nv' || c <= 'k'))
ROLLBACK
INSERT INTO t3 (k, s) VALUES (23, 'gm')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
BEGIN
INSERT INTO t3 (k) VALUES (11)
UPDATE t2 SET n = n + 2 WHERE -22 <= 6
SELECT c, c, b + 8 FROM t2 WHERE (NOT (n <= 50)) OR (NOT (c < 'ghxs'))
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, 5, 'zp')
INSERT INTO t3 (k) VALUES (15), (26)
SELECT * FROM t3
SELECT * FROM t3 WHERE k <> -47
SELECT v FROM t1 WHERE NOT ((v IS NULL) OR (v <> 12))
INSERT INTO t3 (k, s) VALUES (13, 'y'), (16, 'wkuv')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 't'), (13, 'as')
SELECT v + 9 AS al0, v AS al1, name FROM t1 WHERE v <= 30
UPDATE t3 SET s = 'y' WHERE NOT (s = 'euuik')
UPDATE t3 SET s = 'egm' WHERE k IS NOT NULL
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET n = n - 3 WHERE n = -5
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 13, 'e'), (3, 3, 32, 'r'), (2, 0, 46, 'axyk')
DROP TABLE IF EXISTS t1
SELECT k AS al0, s FROM t3
COMMIT
BEGIN
DELETE FROM t1 WHERE NOT ((v - 8 >= -42) AND (v >= 0))
UPDATE t2 SET c = NULL WHERE b % 3 >= -9
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (21, 'h'), (20, 'bhn'), (15, 'c')
UPDATE t1 SET name = name || 'vd', v = v - 5 WHERE (id = v) AND (name > 'v')
INSERT INTO t1 (id, v, name) VALUES (31, -19, 'd'), (2, 5, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'oqo', n = -29 WHERE (n * 2 = -8) AND (n = a)
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (35, -8, 'ssnfp'), (28, 20, NULL), (15, 27, 'aqt')
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -28, 'sopgs')
SELECT n % 7 AS al0, 50 FROM t2
SELECT * FROM t2 WHERE (a % -3 < -30) AND (a > b)
DELETE FROM t1 WHERE ((v + 9 > -6) AND ('e' || name < 'u')) AND ((name < name) AND (name IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (10, 'qamte')
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (13, 'bii'), (23, 't')
COMMIT
BEGIN
UPDATE t1 SET v = v % 7 WHERE name < name
INSERT INTO t1 (id, v, name) VALUES (12, 46, 'mbjgi'), (32, 26, 'mxp')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'raiv'), (0, 5, -19, 'lk')
SELECT k AS al0, s, s FROM t3
SELECT * FROM t3 WHERE s IS NULL
UPDATE t3 SET s = s || 'fmek' WHERE s <> s
SELECT id, name FROM t1 WHERE name || 'prn' = 'sk'
UPDATE t2 SET n = 9 WHERE (b <> a) AND ((-11 <= 1) OR (c = c))
COMMIT
BEGIN
SELECT c FROM t2 WHERE NOT ((c || 'ljamw' > 'mvt') OR (a * 3 <> -34))
UPDATE t3 SET s = 'yoa' WHERE NOT ((k <> -16) AND (s IS NULL))
INSERT INTO t3 (k, s) VALUES (17, NULL), (3, 'wf')
UPDATE t2 SET c = c || 'wekun', n = 9
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 23, 'yjvej'), (1, 0, 50, 'cxour'), (0, 1, 33, 'gzhw')
SELECT name FROM t1 WHERE ((id * 3 < -43) OR (v IS NULL)) AND ((name IS NOT NULL) OR (name = name))
UPDATE t3 SET s = s || 'n' WHERE NOT (NOT (s IS NULL))
COMMIT
BEGIN
DELETE FROM t1 WHERE (v >= 48) OR (NOT (v - 5 = 42))
DELETE FROM t2 WHERE (n <= n) AND (a <= -7)
INSERT INTO t1 (id, v, name) VALUES (39, -34, 'vll')
COMMIT
DELETE FROM t3 WHERE s = s
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (18, 'gp')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT v / 3, id, -24 AS al2 FROM t1
BEGIN
UPDATE t2 SET c = 'f', n = 2 WHERE (NOT (b <= b)) AND (b <> a)
DELETE FROM t2 WHERE c || 'vuyut' >= 'usyta'
UPDATE t1 SET name = name || 'c', v = v % 2 WHERE (v % 7 >= -38) OR (NOT (v + 3 > 26))
INSERT INTO t1 (id, v, name) VALUES (18, -44, 'vfyph'), (20, -31, 'vgojz'), (11, 39, 'sky')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, NULL, 'vnfq'), (2, 0, NULL, 'a')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, NULL, 'tsw'), (4, 2, -30, 'vjrus')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 24, 'fc'), (2, 6, NULL, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2 WHERE NOT (a + 6 < 28)
UPDATE t2 SET c = 'jyffx', n = n + 1 WHERE n % 3 = 11
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3
ROLLBACK
UPDATE t2 SET n = n % -3 WHERE b <= 37
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = -13
SELECT id AS al0, name, id FROM t1 WHERE (-40 = -11) AND (v IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, -37, NULL)
UPDATE t1 SET v = v - 1, name = 'm' WHERE name IS NOT NULL
UPDATE t1 SET name = 'dmlox' WHERE id IS NULL
INSERT INTO t3 (k, s) VALUES (27, 'pitb')
INSERT INTO t1 (id, v, name) VALUES (4, NULL, NULL), (27, 44, NULL), (32, -15, NULL)
UPDATE t1 SET v = 35 WHERE name IS NULL
INSERT INTO t1 (id, v, name) VALUES (33, -20, NULL)
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 40, 'qsynq')
INSERT INTO t1 (id, v, name) VALUES (35, -45, NULL), (13, -43, 'vz')
SELECT k + 5 AS al0 FROM t3 WHERE s >= s
COMMIT
SELECT * FROM t1 WHERE NOT (name || 'ggza' = 'q')
SELECT s, k, s FROM t3 WHERE k % 3 < -31
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2 WHERE c <> c
SELECT * FROM t1
INSERT INTO t1 (id, v, name) VALUES (35, -37, 'gk'), (14, 9, 'sco'), (31, NULL, 'n')
UPDATE t1 SET name = name || 'wai'
UPDATE t1 SET v = v + 1 WHERE (v <> -19) OR (id >= -37)
SELECT a, a + 2 AS al1 FROM t2 WHERE ((b <= b) OR (a < b)) OR (NOT (c || 'tdney' <= 'sxq'))
SELECT k / 7 AS al0, k + 6, s FROM t3 WHERE k <> -12
UPDATE t2 SET c = c || 'qgn', n = -11
DELETE FROM t3 WHERE k + 7 <> -45
INSERT INTO t3 (k, s) VALUES (19, 'mb'), (23, NULL)
INSERT INTO t1 (id, v, name) VALUES (-3, NULL, 'x')
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t3
DELETE FROM t1 WHERE ((v + 9 = 32) AND (v - 6 <> -35)) OR (v <> v)
INSERT INTO t1 (id, v, name) VALUES (39, -35, 'nc')
UPDATE t1 SET v = v % 7, name = 's' WHERE ((2 < -47) AND (name >= name)) AND (NOT (v <> id))
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (2, 5, 'v'), (40, -12, 'lkmqj')
INSERT INTO t3 (k, s) VALUES (11, 'e')
DELETE FROM t3 WHERE NOT ((k % 2 >= -18) AND (s < 'lvby'))
DELETE FROM t2 WHERE c < c
INSERT INTO t1 (id, v, name) VALUES (23, -40, NULL), (29, 9, 'uns')
SELECT name FROM t1 WHERE (NOT (v - 3 < -28)) AND ((v - 6 = 24) AND (v <= id))
INSERT INTO t3 (k, s) VALUES (8, 'pj'), (24, 'wpvxe'), (17, 'u')
COMMIT
BEGIN
UPDATE t2 SET n = n - 8, c = 'cnyrq'
INSERT INTO t3 (k, s) VALUES (7, 'fvf'), (12, 'nuonr'), (13, NULL)
INSERT INTO t3 (k, s) VALUES (14, 'sxue')
DELETE FROM t3
INSERT INTO t3 (k) VALUES (17), (1), (17)
UPDATE t1 SET name = 'vbfkj', v = v % -3 WHERE (NOT (id >= 32)) OR (-28 <= -49)
SELECT name, id AS al1 FROM t1
COMMIT
BEGIN
SELECT s, s FROM t3 WHERE ((s >= s) OR (k >= k)) OR (NOT (k <= k))
DELETE FROM t2 WHERE ('l' || c >= 'od') AND (b < -5)
SELECT * FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t2 WHERE b IS NOT NULL
SELECT * FROM t1 WHERE ((v > 25) AND (name = name)) AND (id = 37)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE NOT ((s IS NULL) OR (k = 40))
DELETE FROM t3
DELETE FROM t3
UPDATE t1 SET v = v % -3
DELETE FROM t2
INSERT INTO t3 (k) VALUES (14), (9)
DELETE FROM t2 WHERE NOT (c || 'eudrt' = 'ogx')
DELETE FROM t1 WHERE (id < 20) AND ((name IS NOT NULL) AND (name <> name))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, 10, 'a')
INSERT INTO t3 (k) VALUES (16), (15), (3)
SELECT n / 3 AS al0, n AS al1 FROM t2 WHERE n < b
DELETE FROM t3
COMMIT
BEGIN
SELECT k, k, -8 AS al2 FROM t3 WHERE (k <= 36) AND (k * 2 <= -23)
UPDATE t1 SET name = 'lz' WHERE (NOT (name IS NULL)) AND (('mit' = 'tqhh') AND (name <= name))
UPDATE t3 SET s = 'seugr' WHERE NOT (k IS NULL)
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (22, 'e'), (28, 'zpl')
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 10, 'ovtap')
UPDATE t2 SET c = 'txhco' WHERE (NOT ('hanov' || c < 'kvj')) OR ((c IS NULL) AND (b > 15))
SELECT k FROM t3
UPDATE t2 SET n = n + 4, c = 'zxgdx'
SELECT v AS al0, id, id FROM t1 WHERE name <= name
COMMIT
BEGIN
DELETE FROM t2
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t3 WHERE NOT (NOT (s = s))
ROLLBACK
SELECT * FROM t2
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t3
UPDATE t1 SET v = v % 7, name = 'qfldf' WHERE id < v
INSERT INTO t1 (id, v, name) VALUES (24, -19, 'ydokn')
SELECT k + 1 AS al0, k, s FROM t3 WHERE ((k < k) AND (k >= -29)) OR (s IS NOT NULL)
SELECT n / 7, n, 8 AS al2 FROM t2 WHERE (c <= c) AND ((a < b) AND ('c' || c = 'sn'))
SELECT * FROM t2 WHERE a = n
SELECT c, b % 3 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, NULL, 'rfw'), (2, 6, -41, NULL)
DELETE FROM t1 WHERE (v > 2) OR ((name <> name) OR (v < id))
UPDATE t2 SET n = n % 2 WHERE (c >= c) OR (NOT (c || 'z' >= 'syah'))
SELECT a, a AS al1, b AS al2 FROM t2
SELECT * FROM t2 WHERE NOT (n < b)
COMMIT
BEGIN
SELECT k AS al0, k / 2, k FROM t3 WHERE s <> s
SELECT * FROM t3 WHERE k <= -14
UPDATE t3 SET s = 'zkcla' WHERE s = s
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t3 SET s = 'e' WHERE NOT (s <= s)
INSERT INTO t1 (id, v, name) VALUES (14, -32, 'qlb'), (-4, 13, 'pqwh')
INSERT INTO t1 (id, v, name) VALUES (25, 4, 'qjzy'), (3, -14, 's'), (11, 33, 'qkzlc')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a % 7, a + 9, n + 8 FROM t2 WHERE (a <> b) OR ('nh' || c <> 'ci')
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, NULL, 'eogho'), (0, 5, -20, 'hkvzt'), (1, 3, 0, 'oyocs')
SELECT -45 FROM t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT v FROM t1
SELECT s, k FROM t3
SELECT name, id FROM t1
DELETE FROM t1 WHERE (NOT (id <> -32)) OR (id <= 33)
INSERT INTO t1 (id, v, name) VALUES (34, NULL, 'fzzsh'), (19, 48, 'uy')
SELECT k AS al0, k - 9 AS al1, k FROM t3 WHERE (k + 2 <> 17) AND (s <> s)
COMMIT
SELECT * FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -49, NULL), (4, 4, NULL, 'cg'), (0, 6, -13, NULL)
SELECT v - 3, id AS al1, id AS al2 FROM t1 WHERE (('c' || name > 'hrdcf') AND (name || 'q' < 'vnuwv')) AND (name IS NULL)
INSERT INTO t1 (id, v, name) VALUES (14, 29, NULL)
SELECT k - 9 AS al0, k AS al1 FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (3, 27, NULL), (23, -44, 'dut'), (21, -49, 'rwg')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 9, 'z'), (5, 1, -10, 'yfgeh')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 12, 'h'), (1, 4, 15, 'z')
DELETE FROM t1 WHERE NOT ((v + 1 >= 2) AND (name || 't' < 'fbuab'))
DELETE FROM t1 WHERE NOT (name IS NOT NULL)
COMMIT
BEGIN
SELECT s, -36 AS al1 FROM t3 WHERE NOT ((k = -12) AND (s < s))
DROP TABLE IF EXISTS t1
INSERT INTO t3 (k, s) VALUES (15, 'dk'), (11, NULL)
SELECT * FROM t3 WHERE ((k <> k) OR (s < s)) OR (NOT ('qz' || s < 'fu'))
UPDATE t1 SET v = 48 WHERE id + 9 <= -16
SELECT * FROM t1 WHERE id + 5 <> 14
SELECT * FROM t2 WHERE c > c
INSERT INTO t1 (id, v, name) VALUES (19, 26, 'y'), (-2, -38, 'e'), (39, -19, 'akt')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
BEGIN
UPDATE t1 SET name = name || 'nyilg' WHERE ((name = name) OR ('y' || name > 'xkve')) OR (id = 18)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT name, v AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 27, 'ggvjk')
UPDATE t2 SET c = c || 'qttf', n = n - 9 WHERE ('gpwvi' || c = 'ifl') AND (NOT (b = n))
INSERT INTO t3 (k, s) VALUES (30, 'inp')
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'mdyso')
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 28, 'y')
SELECT -11, a, n AS al2 FROM t2
SELECT id, id FROM t1 WHERE id IS NULL
UPDATE t1 SET v = v - 7, name = name || 'b'
COMMIT
BEGIN
UPDATE t2 SET c = 's' WHERE c >= c
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t1
UPDATE t1 SET v = v % 2 WHERE id + 6 = -15
SELECT n FROM t2
INSERT INTO t3 (k) VALUES (10), (11), (28)
SELECT s, k FROM t3 WHERE (NOT (k + 4 <> -4)) AND ((s >= s) AND (k + 8 = 36))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2
DROP TABLE IF EXISTS t2
UPDATE t2 SET n = n - 7 WHERE (a < -20) OR ((c < 'hchjc') OR (c > c))
DELETE FROM t1
SELECT c, a, n - 6 AS al2 FROM t2 WHERE b < b
UPDATE t3 SET s = 'h'
UPDATE t2 SET n = n % 2, c = c || 'vaeku' WHERE (b <= a) OR (n IS NOT NULL)
ROLLBACK
UPDATE t3 SET s = 'mga' WHERE k > k
BEGIN
UPDATE t3 SET s = 'owf' WHERE NOT (k <= -27)
SELECT v FROM t1
SELECT v, name, v FROM t1 WHERE v = id
SELECT c, a, b - 7 FROM t2 WHERE NOT (NOT (c IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (18, 'z'), (28, NULL), (25, 'x')
SELECT name FROM t1
SELECT n, c, c FROM t2
UPDATE t1 SET v = v % 7, name = name || 'upss' WHERE name <= name
INSERT INTO t1 (id, v, name) VALUES (37, 35, 'hkmvq')
DELETE FROM t2 WHERE NOT ('ylqhn' >= 'dq')
SELECT a, a + 6, c FROM t2 WHERE NOT (c = c)
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 41, 'gvzp'), (2, 4, -12, NULL)
INSERT INTO t3 (k, s) VALUES (3, 'npsbz')
INSERT INTO t1 (id, v, name) VALUES (8, 31, NULL)
INSERT INTO t3 (k, s) VALUES (22, 'huyx'), (18, 'fyh'), (5, NULL)
SELECT * FROM t1 WHERE 'idf' <= 'wtz'
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -50, 'y'), (2, 0, 44, 'cdujy')
DELETE FROM t1 WHERE (name || 'we' = 'd') OR (v <= 48)
INSERT INTO t3 (k, s) VALUES (24, 'l'), (3, 'qwhsd')
UPDATE t3 SET s = 'er' WHERE NOT ('xcmwl' || s <> 'y')
COMMIT
BEGIN
SELECT k AS al0, s FROM t3 WHERE ('yal' || s >= 'oay') OR (NOT (k IS NULL))
SELECT id + 4 FROM t1 WHERE NOT (name >= name)
UPDATE t1 SET name = name || 'mn', v = v % -3 WHERE v = v
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (9, -4, 'tdask')
DELETE FROM t1 WHERE (name || 'mjuoy' < 'zug') OR ((v + 6 >= -38) AND (name > name))
SELECT k, k + 5 AS al1 FROM t3 WHERE (k = k) AND (k = k)
SELECT b % 2, b AS al1, a AS al2 FROM t2 WHERE a >= n
INSERT INTO t1 (id, v, name) VALUES (2, -29, 'yqn'), (24, -44, 'a'), (15, 36, 'hir')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 18, 'yk')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, 25, 'iuyjh')
SELECT -19 AS al0, v FROM t1
DELETE FROM t1 WHERE (id < 39) OR ((v * 3 <= -27) OR (v < id))
SELECT b AS al0, n + 3, c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -46, 'zpxkd')
INSERT INTO t1 (id, v, name) VALUES (40, -34, 'wbcsj'), (22, 1, 'bhzd')
UPDATE t3 SET s = 'vwxp' WHERE NOT ((k - 2 = -30) AND (k >= k))
SELECT s, k AS al1 FROM t3 WHERE NOT (s < s)
COMMIT
BEGIN
SELECT id % 2 AS al0, id + 5 FROM t1
UPDATE t2 SET c = c || 'j', n = n + 8 WHERE NOT (a > 27)
SELECT c, c FROM t2 WHERE ((n = b) OR (a * 2 < -18)) OR ((a = -11) OR (n = -17))
SELECT v FROM t1
INSERT INTO t3 (k, s) VALUES (27, 'yf'), (0, NULL)
UPDATE t1 SET v = v % 3, name = 'bawh'
DELETE FROM t3 WHERE k % 7 >= -50
SELECT * FROM t3 WHERE 18 < -32
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE NOT ((v < -38) OR (name IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (30, 22, 'aff')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v AS al0, name, v AS al2 FROM t1 WHERE NOT (id <> id)
INSERT INTO t3 (k, s) VALUES (18, 't'), (19, 'asxf'), (11, 'z')
SELECT * FROM t1 WHERE id IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (9, 2, 'xti')
DELETE FROM t2
SELECT * FROM t1 WHERE v IS NOT NULL
INSERT INTO t3 (k, s) VALUES (24, 'nm'), (2, 'ax')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 11, 'cgn'), (5, 2, -10, 'slxj'), (6, 1, 14, 'hlfqx')
DELETE FROM t2 WHERE NOT ((c = c) OR (c >= c))
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (5)
UPDATE t1 SET name = 'ezz', v = v + 1
SELECT * FROM t3 WHERE NOT ((k - 8 > 9) OR ('alnuo' || s > 'woat'))
DELETE FROM t3 WHERE s = s
DELETE FROM t3 WHERE (s = s) AND ((k + 3 = 17) OR (s IS NULL))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT k - 3 AS al0, k FROM t3 WHERE (s IS NULL) AND (k <= k)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -45, 'hwj')
SELECT k, k AS al1 FROM t3 WHERE NOT ((k - 7 = -6) OR ('i' > 'mxzdb'))
DELETE FROM t2 WHERE NOT (('wduv' <> 'jdni') AND (n + 3 = -16))
SELECT k + 9 AS al0, k, k FROM t3 WHERE k * 2 <= 17
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 1, 'kgtn')
INSERT INTO t3 (k) VALUES (26)
SELECT * FROM t2 WHERE (c > 'h') OR (a % -3 < -44)
SELECT * FROM t3 WHERE ((k < 12) AND (k + 5 >= 26)) AND (NOT (k + 1 < -36))
UPDATE t1 SET name = name || 'izzwx' WHERE NOT ((name < 'xwcop') OR (v % 3 <= 40))
SELECT k AS al0, k FROM t3
COMMIT
SELECT c, a, n / -3 AS al2 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'thz')
UPDATE t1 SET name = 'h'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, -10, 'axga')
SELECT v AS al0 FROM t1 WHERE id % 3 <> -43
UPDATE t2 SET c = 'yonyw', n = -1 WHERE -16 <= -35
INSERT INTO t1 (id, v, name) VALUES (-5, 20, 'ffhbe'), (10, 25, 'lnec')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -3, 'nfji')
UPDATE t3 SET s = 'scn' WHERE NOT ((k < -14) AND (s IS NOT NULL))
UPDATE t2 SET c = 'hzb', n = n + 8 WHERE (c <> c) AND ((c <= 'jywl') OR (a - 1 >= 16))
SELECT * FROM t3
SELECT c, b % 7 AS al1, n + 8 AS al2 FROM t2 WHERE n IS NULL
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 19, 'wtnk'), (4, 0, -6, 'mbgcf')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 34, 'd'), (0, 0, 7, 't')
INSERT INTO t1 (id, v, name) VALUES (3, 42, 'csyx'), (26, -44, 'khstk'), (23, NULL, 'jxl')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = s || 'ohzxd' WHERE (k IS NULL) AND (s IS NOT NULL)
INSERT INTO t3 (k, s) VALUES (5, 'x')
SELECT k % -3, k AS al1 FROM t3 WHERE (s IS NULL) OR (('y' || s >= 'hm') OR (k <= k))
SELECT a / 2, b FROM t2 WHERE (b - 3 < 13) OR ('o' || c < 'xqnt')
INSERT INTO t1 (id, v, name) VALUES (10, 27, 'rs')
INSERT INTO t3 (k) VALUES (0), (25)
UPDATE t3 SET s = 'gn' WHERE ((k <= -31) OR (k + 4 = 31)) AND (13 = -2)
UPDATE t3 SET s = 'ixqj' WHERE (k <> 16) AND (s <> 'kcvy')
SELECT s, s, k FROM t3 WHERE (NOT (k IS NOT NULL)) AND (k <= k)
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (22, 'u')
INSERT INTO t3 (k, s) VALUES (0, 'ax')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id AS al0, 39 AS al1, id FROM t1 WHERE ((id > -37) AND (id >= v)) AND (id >= v)
SELECT id / 7 AS al0 FROM t1
COMMIT
SELECT * FROM t3 WHERE (k * 3 > -15) OR (NOT (k % 3 <> 15))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (17, 'rbx'), (21, 'orua'), (12, 'v')
DELETE FROM t3 WHERE k < -37
UPDATE t2 SET c = c || 'p', n = n % 3 WHERE c = c
SELECT * FROM t3 WHERE s <> 'sawm'
UPDATE t2 SET n = n + 6, c = 'bko' WHERE (NOT (c <= c)) AND ((c = 'n') OR (a >= 28))
INSERT INTO t1 (id, v, name) VALUES (12, 36, 'oysh'), (35, 28, 'f'), (38, -37, 'lql')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE c >= c
DROP TABLE t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1
SELECT c, c, c FROM t2 WHERE (c = c) OR (-32 = 31)
SELECT b / -3, -12 AS al1, n FROM t2 WHERE (NOT (n >= -3)) OR (44 <> 13)
INSERT INTO t1 (id, v, name) VALUES (16, 37, 'ypg'), (2, NULL, 'weut'), (5, 32, 'hgacw')
COMMIT
SELECT v / -3, name, 0 FROM t1 WHERE (name < name) OR (NOT (id - 1 < -32))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT s FROM t3 WHERE k > -35
DELETE FROM t2 WHERE a <= 16
SELECT id, v % 7, v FROM t1
UPDATE t3 SET s = s || 'k' WHERE ((k IS NULL) OR (s <> s)) AND (k * 2 < 10)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (1), (19), (17)
UPDATE t1 SET v = v + 6, name = 'vqjvx' WHERE NOT ((name >= name) OR ('bku' || name <> 'uzdel'))
SELECT * FROM t3 WHERE NOT ((s IS NOT NULL) AND (k + 6 <= -16))
DELETE FROM t2 WHERE c || 'v' > 'liyf'
DROP TABLE t1
UPDATE t3 SET s = 'ri' WHERE ((k IS NULL) OR (s IS NULL)) OR ((s || 'rd' <> 'rf') AND (k = -30))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, NULL, 'skuz'), (1, 2, NULL, 'mfee')
SELECT n, a % 3 AS al1 FROM t2 WHERE c >= c
SELECT name, name FROM t1 WHERE NOT (NOT ('slo' <= 'vqa'))
SELECT s, s FROM t3 WHERE NOT (-36 = -3)
UPDATE t1 SET name = 'p', v = v % 3
UPDATE t3 SET s = s || 'xmyh' WHERE (('e' <> 'rvse') OR (k + 7 <> 30)) AND (s <> s)
COMMIT
BEGIN
SELECT s, k, k AS al2 FROM t3 WHERE k IS NOT NULL
DELETE FROM t3 WHERE NOT (s <= s)
UPDATE t1 SET v = v - 9, name = 'hbloc' WHERE (NOT (-17 <> 1)) AND (name > name)
DELETE FROM t3 WHERE k <= -23
UPDATE t1 SET v = v - 1, name = name || 'lc' WHERE id IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (16, -19, 'dbdsv'), (31, 31, 'g'), (25, 47, 'jswwb')
UPDATE t1 SET name = 'zuyx', v = v % 7 WHERE (name IS NOT NULL) AND ((name IS NOT NULL) AND ('mvqrm' < 'c'))
UPDATE t3 SET s = s || 'i' WHERE s || 'n' < 'jjng'
INSERT INTO t3 (k, s) VALUES (13, 'ngcq'), (6, 'd'), (6, 'na')
SELECT b / 7, n FROM t2 WHERE ('ncpu' || c < 'scqsz') AND (c <= c)
DELETE FROM t2 WHERE n - 8 > -33
UPDATE t3 SET s = 'jtp' WHERE k < -32
SELECT k, k, -12 AS al2 FROM t3 WHERE (s >= s) OR (NOT (s || 'f' <> 'dss'))
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n + 4 AS al0, b, n AS al2 FROM t2 WHERE (b > -3) AND (c || 'sqw' >= 'mgwc')
DELETE FROM t1
COMMIT
UPDATE t3 SET s = s || 'vjuzy' WHERE ((s || 'izhpm' >= 'kughe') OR (k * 3 >= 36)) AND (s > 'xx')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE name || 'fku' < 'ya'
SELECT k AS al0 FROM t3 WHERE s > s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (8, 'xamb'), (20, 'zeo'), (3, 'cbksd')
UPDATE t1 SET name = 'doxvj', v = -8 WHERE name <> 'z'
DELETE FROM t2 WHERE b < 31
SELECT * FROM t1 WHERE (NOT (name = name)) OR (NOT (name >= name))
DROP TABLE IF EXISTS t3
SELECT * FROM t3 WHERE (k IS NULL) AND (k + 5 <> -19)
SELECT * FROM t1 WHERE NOT ((name <> name) AND (v IS NOT NULL))
SELECT * FROM t3 WHERE k * 3 <> 16
SELECT c, b FROM t2 WHERE ((b < b) AND (c < c)) AND (c < c)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'srmc' WHERE s IS NULL
INSERT INTO t1 (id, v, name) VALUES (18, 3, NULL)
SELECT * FROM t1 WHERE ((v = -11) OR (id < 20)) AND (v IS NOT NULL)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'gkeh' WHERE s IS NULL
UPDATE t3 SET s = 'ndg'
UPDATE t3 SET s = 'hwth' WHERE k * 3 = 13
DELETE FROM t3 WHERE s = s
SELECT a - 8 AS al0, b, 14 AS al2 FROM t2
SELECT * FROM t2 WHERE a <= 5
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -29, 'ijs')
INSERT INTO t3 (k, s) VALUES (1, 'hvgzw')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT k + 2 AS al0, k, k - 4 AS al2 FROM t3 WHERE 'otzja' || s >= 'flzac'
UPDATE t2 SET n = n + 4, c = c || 'abf' WHERE (NOT (a + 9 < -18)) AND (c || 'xqv' >= 'nlwfl')
COMMIT
BEGIN
SELECT k - 5 AS al0 FROM t3 WHERE s || 'cc' >= 're'
UPDATE t3 SET s = 'ec'
UPDATE t2 SET c = c || 'j' WHERE b <= b
SELECT * FROM t1 WHERE v = v
UPDATE t1 SET name = name || 'm', v = v + 8 WHERE NOT ((v > -30) AND (v >= 17))
UPDATE t1 SET v = v + 6 WHERE ((v > 36) OR (name = name)) OR ((name <> name) OR (name <> name))
ROLLBACK
BEGIN
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'wvsdo'
INSERT INTO t3 (k, s) VALUES (11, 'wae'), (4, 'mmy'), (20, 'k')
DELETE FROM t2 WHERE (b > -34) AND ('nzi' >= 'ygi')
SELECT c, a - 7 FROM t2 WHERE NOT (n <= b)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT -15 AS al0 FROM t2 WHERE ((a <> b) AND (n IS NULL)) AND ((a <> -40) AND (b < -5))
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k FROM t3 WHERE ((k + 1 = -26) AND (s || 'ao' > 'wskzt')) OR (-42 = -48)
INSERT INTO t3 (k, s) VALUES (18, 'luzzb'), (30, 'o'), (28, NULL)
INSERT INTO t1 (id, v, name) VALUES (19, 0, 'oxwk'), (20, 26, 'z')
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET n = 12 WHERE ((a > n) AND (a % 3 = -10)) AND ((c IS NULL) OR (b + 7 > -48))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -16, 'odr'), (2, 2, 36, 'lfmbn')
SELECT * FROM t1
DELETE FROM t3 WHERE NOT (NOT (s IS NOT NULL))
SELECT k, k AS al1, s FROM t3
SELECT s, k FROM t3 WHERE k < k
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 8, 'lmx'), (1, 6, 39, 'bir'), (6, 6, 43, 'fhpm')
UPDATE t1 SET v = v % 2 WHERE v % -3 <= -18
INSERT INTO t3 (k, s) VALUES (30, 'nwq'), (11, 'inh'), (2, 'mapqi')
SELECT s, s, k FROM t3 WHERE NOT (k < -29)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, -36, NULL)
INSERT INTO t1 (id, v, name) VALUES (-4, -28, 'lui'), (19, 10, 'rfhzv')
UPDATE t1 SET v = v - 1, name = name || 'mtn'
INSERT INTO t1 (id, v, name) VALUES (13, NULL, 'iqhf'), (18, NULL, 'ay'), (33, 28, NULL)
DELETE FROM t1
SELECT n AS al0, n, a + 1 FROM t2 WHERE b % 3 >= 43
SELECT * FROM t1 WHERE (name || 'vjyy' = 'jb') AND (-32 > -5)
INSERT INTO t3 (k, s) VALUES (14, 'wus'), (29, 'lk')
UPDATE t2 SET n = n - 9
UPDATE t3 SET s = s || 'wk'
SELECT * FROM t1
SELECT k, s, s FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4, name = name || 'khll' WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (8, -4, NULL)
UPDATE t3 SET s = s || 'ulzw' WHERE ((k < k) AND (s || 'zaclc' <> 'n')) AND ((45 >= 32) OR ('bzvmf' || s > 'nahw'))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t1 WHERE v IS NULL
SELECT * FROM t3 WHERE 'pifxi' || s <> 'h'
COMMIT
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
UPDATE t1 SET v = 12
SELECT k, k FROM t3 WHERE s IS NOT NULL
DROP TABLE IF EXISTS t2
UPDATE t3 SET s = 'ome' WHERE NOT ((k IS NOT NULL) AND (k IS NOT NULL))
UPDATE t2 SET c = c || 's', n = n % -3 WHERE (n + 1 <> -34) OR (a <> 41)
COMMIT
SELECT * FROM t2 WHERE ((b = n) OR (c || 'wg' = 'e')) AND ((c <= 'ryi') AND (c >= c))
BEGIN
SELECT v + 7, name, id + 1 AS al2 FROM t1 WHERE ((v + 3 <= 28) OR (name > name)) AND (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, 43, 'w'), (3, 4, -22, 'b'), (5, 3, NULL, NULL)
INSERT INTO t1 (id, v, name) VALUES (27, 22, 'bjqm')
INSERT INTO t3 (k, s) VALUES (20, 'vgphv'), (19, 'k'), (22, 'anx')
UPDATE t1 SET name = 'esfsi' WHERE ((name >= name) AND (v IS NULL)) AND (('fgn' || name > 'vva') AND (id <= id))
UPDATE t2 SET c = c || 'wj'
DELETE FROM t3 WHERE NOT (NOT (k - 6 <= 49))
UPDATE t2 SET n = n + 1 WHERE NOT ((n + 3 > 16) OR (c || 'ibvy' <= 'y'))
COMMIT
DELETE FROM t3 WHERE k + 5 <> -31
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v + 4
SELECT * FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, -24, 'l')
SELECT a, c, b % -3 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t3
ROLLBACK
BEGIN
SELECT k - 4 AS al0, k - 5, 17 FROM t3 WHERE (NOT (k > 39)) OR ((k + 8 = -5) AND (s > s))
UPDATE t1 SET v = v + 4 WHERE (('yjicy' || name > 'dw') OR (v * 3 > -40)) AND (NOT (id < -37))
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (39, NULL, 'yhhl'), (-2, 21, 'ifn'), (-2, 47, 'jc')
INSERT INTO t1 (id, v, name) VALUES (7, -33, 'a'), (-1, -33, NULL), (30, 19, 'kjq')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 17, 'hvj')
SELECT n - 8, c FROM t2 WHERE n > -20
UPDATE t1 SET v = v % 2, name = 'auhww'
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 2, 'qbff'), (3, 6, 33, NULL), (5, 3, 23, 'j')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 22, 'xz')
INSERT INTO t3 (k) VALUES (13), (17), (20)
UPDATE t3 SET s = s || 'h' WHERE (k > k) AND (NOT (k % 2 < -19))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (29, 'pavy')
SELECT * FROM t3 WHERE k = k
INSERT INTO t3 (k) VALUES (30)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 12, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id % 3 FROM t1 WHERE 30 > -11
UPDATE t2 SET c = 'wlgrg' WHERE c < c
SELECT k / -3, k, k FROM t3 WHERE NOT (NOT (k < k))
SELECT n, a, a FROM t2
INSERT INTO t1 (id, v, name) VALUES (36, 2, NULL)
INSERT INTO t3 (k, s) VALUES (12, 't')
INSERT INTO t3 (k, s) VALUES (27, 'gamae'), (3, 's'), (13, 'xkg')
INSERT INTO t3 (k, s) VALUES (24, 'cvx')
SELECT n + 5 AS al0 FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT n AS al0, b + 2, b FROM t2
DELETE FROM t2 WHERE a <= n
UPDATE t2 SET c = NULL, n = n % 7
SELECT b % 7 AS al0 FROM t2 WHERE a = 18
UPDATE t3 SET s = 'zxlzm' WHERE NOT (k < -18)
SELECT k % 7, s, k - 7 AS al2 FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, -29, 'r'), (1, 1, -4, NULL)
SELECT 5 AS al0, k AS al1, s FROM t3
INSERT INTO t3 (k, s) VALUES (27, 'ffk'), (26, 'wfh')
UPDATE t2 SET n = n + 6 WHERE (NOT (a - 2 = -37)) AND (7 >= 48)
UPDATE t2 SET n = -42, c = 'cag' WHERE b <> b
INSERT INTO t3 (k) VALUES (13), (8), (7)
DELETE FROM t2
SELECT c, a + 7, a FROM t2 WHERE n <= -7
SELECT k, s, k FROM t3
UPDATE t2 SET c = 'qif' WHERE c IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = 23, c = c || 'azrj' WHERE a IS NULL
INSERT INTO t3 (k) VALUES (16), (18), (12)
UPDATE t3 SET s = 'cafl' WHERE (NOT (k IS NOT NULL)) OR ((s IS NOT NULL) AND (s IS NULL))
DELETE FROM t3 WHERE ((s || 'taazc' = 'yq') OR (-22 >= 16)) AND (s <= s)
SELECT name, name, id AS al2 FROM t1 WHERE ((name > name) OR (id <> v)) OR (NOT (id * 3 = 0))
DELETE FROM t1 WHERE (NOT (id = id)) AND (id <> id)
DELETE FROM t2 WHERE n IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (13, 29, 'jemj'), (23, 40, 'k')
SELECT 21, c FROM t2 WHERE ((a <= b) OR (b >= b)) AND (c || 'wluxe' <> 'zems')
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT c FROM t2 WHERE b > 9
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = s || 'fti' WHERE s >= s
INSERT INTO t1 (id, v, name) VALUES (18, -25, NULL), (12, 16, 'y'), (12, 4, 'aq')
UPDATE t2 SET n = -6, c = c || 'qswb' WHERE c = c
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -33, 'a')
DELETE FROM t3 WHERE k IS NOT NULL
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 23, 'jv'), (5, 5, 1, 'jkh')
SELECT k AS al0 FROM t3
UPDATE t2 SET c = 'ce' WHERE (b % 2 <= 6) OR ((c > c) OR (b < -33))
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v - 3, name = name || 'ejhmu' WHERE (NOT (v <= v)) OR ((name IS NOT NULL) OR (v > -33))
SELECT n AS al0 FROM t2 WHERE NOT ((c <> 'rcxlk') OR (c || 'd' >= 'rgzfi'))
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -14, 'wca'), (6, 1, NULL, 'f'), (4, 6, 19, 'yuyjq')
INSERT INTO t3 (k) VALUES (3), (18)
SELECT k, k % 7 FROM t3
SELECT 36 AS al0, k FROM t3 WHERE (k <= -21) AND (s IS NULL)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 14, NULL)
UPDATE t3 SET s = s || 'lhin'
SELECT b / 7 AS al0 FROM t2
DELETE FROM t3 WHERE ((s >= s) AND (s = 'fdrhf')) AND (s IS NULL)
COMMIT
BEGIN
UPDATE t3 SET s = 'g' WHERE (k IS NOT NULL) AND (11 >= 46)
INSERT INTO t3 (k, s) VALUES (27, 'l'), (27, NULL), (28, 'dpzi')
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (34, -20, NULL), (15, -17, NULL)
INSERT INTO t1 (id, v, name) VALUES (6, 14, 'azaj'), (-4, 44, 'jft')
DELETE FROM t2 WHERE n <= 37
ROLLBACK
BEGIN
SELECT s, s FROM t3
UPDATE t2 SET c = c || 'nnzcj', n = -20 WHERE a % 2 >= -37
UPDATE t2 SET n = 1 WHERE a <= -45
INSERT INTO t3 (k, s) VALUES (13, 'xe'), (24, 'ra'), (17, NULL)
INSERT INTO t3 (k, s) VALUES (7, 'wcafm')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT * FROM t3 WHERE ((s IS NOT NULL) OR ('tsgao' || s >= 'e')) OR (NOT (s < s))
SELECT a - 2 AS al0 FROM t2
COMMIT
SELECT v AS al0, id / 7 AS al1 FROM t1
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'sq'), (1, 50, 'osgk'), (14, -12, 'szidz')
SELECT * FROM t3 WHERE NOT (NOT (s <> 'mkekx'))
COMMIT
SELECT * FROM t3 WHERE (NOT (k <= k)) OR ((k IS NOT NULL) OR (s IS NULL))
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t3 WHERE NOT (k = k)
UPDATE t2 SET c = 'rmgr' WHERE c <> c
UPDATE t1 SET name = 'v' WHERE ((id + 6 <= 37) AND (v - 4 > 2)) AND ((name <= name) OR (id < id))
UPDATE t1 SET v = v + 4
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -40, NULL)
UPDATE t1 SET v = -20, name = name || 'lig'
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t2 WHERE a - 7 <= -41
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (18, 46, NULL), (33, -8, 'txbc')
DELETE FROM t2 WHERE a IS NULL
COMMIT
BEGIN
UPDATE t2 SET n = n + 9, c = c || 'be'
SELECT n FROM t2 WHERE c || 'xnb' = 'ghl'
UPDATE t1 SET name = 't', v = v + 3 WHERE name = name
INSERT INTO t3 (k, s) VALUES (26, 'ncuar')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT a + 6, b - 3 FROM t2 WHERE ((n % 7 >= 46) OR (b <= b)) OR ((n IS NULL) OR (b IS NOT NULL))
SELECT k, s, s FROM t3
DELETE FROM t2
SELECT id, v AS al1, v FROM t1 WHERE ((id <= -42) AND (name < name)) OR (NOT (name <> name))
SELECT * FROM t2
SELECT * FROM t2
COMMIT
UPDATE t2 SET n = -3 WHERE NOT (c < c)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT s, k + 6 AS al1, k FROM t3 WHERE k + 4 <> -21
INSERT INTO t1 (id, v, name) VALUES (20, -49, 'cz'), (39, 6, 'b'), (28, -45, NULL)
SELECT * FROM t1
SELECT c FROM t2 WHERE n <> -17
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (29, 'pxv'), (10, NULL), (12, 'c')
UPDATE t2 SET c = c || 'c', n = n % 3
SELECT * FROM t2 WHERE b * 2 = 34
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 15, 'odz'), (5, 2, 8, 'wyu'), (1, 2, -37, 'jipp')
COMMIT
BEGIN
SELECT k AS al0, k FROM t3 WHERE (k + 2 < -15) AND (k + 5 = -3)
INSERT INTO t1 (id, v, name) VALUES (20, 35, NULL)
SELECT * FROM t3 WHERE s > 'h'
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, -4, 'enqno'), (2, 0, 0, 'eqqq')
INSERT INTO t1 (id, v, name) VALUES (33, -17, 'dlep')
UPDATE t2 SET c = c || 'rnf', n = n % -3 WHERE (NOT (c IS NOT NULL)) OR (NOT (a + 2 < -47))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k + 9 AS al0 FROM t3 WHERE ((k >= k) OR (s || 'cwii' >= 'xwles')) AND (s IS NOT NULL)
SELECT * FROM t3 WHERE NOT (s >= s)
DELETE FROM t3 WHERE 'dusth' || s <= 'puaxq'
DELETE FROM t2 WHERE c < c
UPDATE t1 SET name = 'q', v = v + 2 WHERE ('nowbl' || name <> 'irh') OR ((v > id) OR (id < id))
DELETE FROM t1 WHERE NOT (id + 8 <= 19)
DROP TABLE t1
COMMIT
UPDATE t3 SET s = 'agiid' WHERE s < s
BEGIN
UPDATE t1 SET name = name || 'dswj' WHERE NOT (NOT (id <= -36))
DELETE FROM t2 WHERE NOT ((a = -9) OR (c < c))
SELECT k / 2, k FROM t3 WHERE s <> s
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 11, 'gfjq'), (5, 6, 8, 'f'), (4, 0, -5, 'e')
COMMIT
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -30, 'tg'), (6, 3, 42, 'vs')
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT n AS al0, a FROM t2 WHERE (NOT (a < b)) OR ((b >= b) AND (a + 7 >= -26))
SELECT v, 22, name FROM t1
INSERT INTO t3 (k) VALUES (20), (21), (5)
UPDATE t3 SET s = s || 'yjl' WHERE (k < 40) AND (k <= 27)
SELECT b AS al0, a + 3 AS al1, b AS al2 FROM t2 WHERE (('b' || c <= 'iwcn') AND (c IS NOT NULL)) AND ((c < c) AND (c || 'mtd' < 'kj'))
INSERT INTO t3 (k, s) VALUES (26, NULL)
SELECT name, v + 9 FROM t1
INSERT INTO t1 (id, v, name) VALUES (39, -3, 'yqwl'), (11, 48, 'p')
SELECT s, k, s FROM t3 WHERE NOT ((k <> k) AND (k IS NULL))
INSERT INTO t3 (k, s) VALUES (19, 'xtwz'), (29, NULL)
DELETE FROM t3
COMMIT
SELECT 11 AS al0 FROM t3 WHERE (k <> k) OR (s IS NULL)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
BEGIN
DELETE FROM t2
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE NOT (a % -3 <= -32)
INSERT INTO t3 (k) VALUES (14), (4)
UPDATE t2 SET c = c || 'wmr' WHERE (c IS NOT NULL) AND ((b <= 22) OR (n IS NULL))
INSERT INTO t3 (k, s) VALUES (23, 'or'), (1, 'o'), (13, 'yaxx')
ROLLBACK
SELECT name FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'thw'), (5, 'l'), (27, 'dleyp')
INSERT INTO t1 (id, v, name) VALUES (15, NULL, 'dnlx'), (25, NULL, 'i'), (3, -11, 'qtd')
SELECT * FROM t3 WHERE ((k + 6 < -13) AND (k <> -2)) AND (NOT (k > k))
UPDATE t2 SET n = n - 3
INSERT INTO t3 (k) VALUES (2)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b, a AS al1 FROM t2
INSERT INTO t3 (k, s) VALUES (0, 'hr'), (7, 'lxwrb'), (30, 'ndp')
INSERT INTO t1 (id, v, name) VALUES (24, -48, 'bra'), (23, -33, NULL), (35, 8, 'hza')
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, 6, 'me'), (2, 5, NULL, 'ozg'), (4, 3, NULL, 'ftnib')
UPDATE t1 SET v = v - 9, name = 'kx'
INSERT INTO t1 (id, v, name) VALUES (34, -20, 'dmza')
INSERT INTO t3 (k, s) VALUES (27, 'ao')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 40, 'tpzxr'), (6, 1, -3, 'mfuzy')
UPDATE t1 SET name = name || 's' WHERE name IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (9, NULL, NULL), (29, NULL, 'cb')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT -39 AS al0, k FROM t3 WHERE NOT (k <= -33)
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -43, 'hqfw')
UPDATE t2 SET c = 'ks', n = n - 4 WHERE NOT ((c >= 'mo') AND (b + 3 <= -43))
UPDATE t2 SET n = 16 WHERE ('s' = 'ie') OR (NOT (c IS NULL))
DELETE FROM t3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, 35, 'ywblw'), (30, -8, 'ir'), (5, -32, 'od')
UPDATE t2 SET n = 30
DELETE FROM t1 WHERE name || 'j' <= 'awmt'
INSERT INTO t3 (k, s) VALUES (25, 'lz')
UPDATE t1 SET name = 'fg', v = v + 5 WHERE (NOT (v <> id)) OR (v >= v)
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'usj'), (5, 2, -18, 'bqkok'), (3, 0, -14, 'zbpf')
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'abamd'), (0, -1, 'u')
SELECT k, s FROM t3 WHERE k + 6 <> -32
UPDATE t1 SET name = name || 'pggp', v = -1 WHERE ((id <> v) AND (name = name)) AND (id >= v)
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t1 SET v = v + 4 WHERE -24 >= 25
COMMIT
SELECT k + 7 AS al0 FROM t3 WHERE s IS NULL
INSERT INTO t3 (k, s) VALUES (27, 'f')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (18, NULL), (1, 'g'), (22, 'ooj')
UPDATE t1 SET name = 'nm' WHERE v - 7 <= 4
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -49, 'cg'), (3, 2, 37, 'qfpdz'), (0, 0, 50, 'o')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -38, 'q')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -42, 'jve'), (4, 0, -16, NULL), (2, 2, -45, 'gl')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 9, 'ufad'), (5, 0, NULL, 'csnq'), (6, 2, NULL, 'ygb')
INSERT INTO t3 (k, s) VALUES (17, 'hc'), (12, 'iw'), (9, 'bdap')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k - 5, k, k FROM t3 WHERE s <> s
COMMIT
INSERT INTO t1 (id, v, name) VALUES (14, 37, 'ytvy'), (20, -15, 'qthz'), (16, -8, 'hcvmk')
UPDATE t1 SET v = v % 7, name = 'dtprz'
BEGIN
INSERT INTO t3 (k) VALUES (4)
UPDATE t1 SET v = 39 WHERE (NOT (v IS NOT NULL)) OR (NOT (name <> 'j'))
UPDATE t1 SET v = 45 WHERE name > name
INSERT INTO t1 (id, v, name) VALUES (22, 50, 'snnwq'), (5, 7, 'suqex')
UPDATE t2 SET n = n - 1 WHERE (n + 7 = -43) OR (c IS NULL)
COMMIT
SELECT v % 2 AS al0, v FROM t1
BEGIN
DELETE FROM t1
SELECT id FROM t1
COMMIT
SELECT b % 2 AS al0, b + 7 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'wpbp' WHERE 6 <> -16
UPDATE t1 SET v = v - 8, name = name || 'lstj' WHERE (id >= -15) AND ((id <= v) AND ('zr' || name <> 'zjtb'))
SELECT * FROM t3 WHERE 'ntjca' || s <> 'nuyrr'
UPDATE t3 SET s = 'lgqbk' WHERE s IS NULL
UPDATE t2 SET n = -44 WHERE b IS NULL
SELECT c, a FROM t2 WHERE c IS NULL
INSERT INTO t3 (k) VALUES (4), (20), (10)
INSERT INTO t1 (id, v, name) VALUES (39, NULL, 'vkx'), (7, 31, NULL), (-1, 17, NULL)
SELECT a + 4 AS al0, n FROM t2 WHERE (c <> 'wrm') OR (27 = 34)
DELETE FROM t2
DELETE FROM t1 WHERE NOT (NOT (id - 4 > 18))
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, NULL), (1, 3, 29, 'o')
UPDATE t3 SET s = 'ff' WHERE NOT (s >= s)
SELECT k, k % 3 FROM t3
DELETE FROM t1
INSERT INTO t1 (id, v, name) VALUES (22, -41, 'qemq'), (40, 6, 'gdlz'), (26, 38, 'exfx')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 50, 'm'), (0, 2, -12, NULL)
SELECT n / -3 AS al0 FROM t2 WHERE a <> n
UPDATE t3 SET s = 'ze' WHERE s IS NULL
DELETE FROM t2
UPDATE t1 SET v = v % -3, name = 'xrw' WHERE (id >= -9) AND (id > v)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT s FROM t3 WHERE (NOT (k - 9 > -40)) AND (k >= 50)
DELETE FROM t1 WHERE NOT (v = id)
SELECT n, -37 AS al1, b FROM t2 WHERE n + 7 = -12
INSERT INTO t1 (id, v, name) VALUES (39, 36, 'e'), (11, 23, 'lwmsj'), (19, -18, NULL)
UPDATE t3 SET s = s || 'nsct' WHERE s || 'bkes' >= 'scp'
SELECT k - 1, k, k FROM t3 WHERE k * 3 >= -48
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT v, 45 AS al1 FROM t1 WHERE 'b' || name = 'asx'
UPDATE t2 SET c = 'eu', n = n % 3 WHERE b * 2 <> 27
SELECT a + 9 AS al0 FROM t2 WHERE NOT (a = n)
SELECT s FROM t3 WHERE k < -29
SELECT k FROM t3 WHERE ('bf' <= 'xph') AND (k > -22)
DELETE FROM t2
DELETE FROM t1 WHERE (id = v) AND (v + 4 >= -32)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t1 SET name = name || 'jvem', v = v % -3
SELECT * FROM t3 WHERE ((s >= s) OR (s = s)) AND (k <> k)
COMMIT
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2
UPDATE t3 SET s = 'n' WHERE NOT (NOT (s = s))
INSERT INTO t3 (k, s) VALUES (26, 'yhzv'), (15, 'e'), (16, 'pnub')
UPDATE t3 SET s = 'xmajz' WHERE NOT (k % 7 = -47)
DELETE FROM t3 WHERE (k * 2 = 15) OR ((k < k) OR (k - 8 >= -2))
SELECT name, id FROM t1 WHERE name <> name
UPDATE t2 SET c = c || 'j', n = n - 4 WHERE n >= 21
UPDATE t2 SET c = c || 'k', n = n % 7 WHERE c IS NOT NULL
INSERT INTO t3 (k, s) VALUES (13, 'hjlnf'), (5, 'j'), (29, 'kw')
DELETE FROM t2
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, 11, 'hfrm')
INSERT INTO t1 (id, v, name) VALUES (40, 39, NULL), (18, NULL, 'zwvv'), (18, 36, 'q')
UPDATE t3 SET s = 'wwyz' WHERE s < s
SELECT k, k FROM t3 WHERE k * 3 < 43
SELECT name FROM t1
INSERT INTO t3 (k, s) VALUES (17, 'l'), (0, NULL), (1, 'tqkmm')
UPDATE t2 SET n = n - 9
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (19, 5, 'bvm'), (22, 24, 'n')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -1, NULL), (6, 1, 5, 'sqg'), (6, 0, -44, 'lmc')
INSERT INTO t1 (id, v, name) VALUES (6, -12, 'n'), (38, -17, 'vpo'), (-4, 3, 'ts')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT c, n AS al1 FROM t2
DELETE FROM t1 WHERE -46 = -13
UPDATE t2 SET n = 11 WHERE NOT (a > b)
SELECT k / -3 AS al0, k FROM t3 WHERE s <> 'vxscf'
INSERT INTO t3 (k, s) VALUES (2, 'cwf'), (0, 'c')
INSERT INTO t3 (k, s) VALUES (29, 'kmrd'), (1, 'aes')
SELECT n FROM t2
SELECT v + 2, v, id % 7 AS al2 FROM t1
DELETE FROM t3 WHERE ((k > k) OR (s < s)) OR ('zc' || s > 'fqj')
SELECT * FROM t2 WHERE c = c
SELECT * FROM t1 WHERE ((name || 'mdf' = 'q') AND ('fp' >= 'xx')) AND (name IS NULL)
DELETE FROM t3
ROLLBACK
BEGIN
SELECT v AS al0, v, name FROM t1 WHERE ((v - 3 <= -37) AND (v < v)) OR (v <= -28)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -3, 'uvj')
SELECT s, k, k % 3 AS al2 FROM t3 WHERE s >= s
SELECT * FROM t3
UPDATE t1 SET name = 'ox', v = v % 7 WHERE name <> name
UPDATE t1 SET v = v + 6 WHERE NOT (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 13, 'tb'), (0, 0, -21, 'amwpf'), (6, 4, NULL, 'fymn')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t2 WHERE -22 = 45
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3
SELECT k % 2, s FROM t3 WHERE ('sogz' || s <> 'wzvq') AND (k <= k)
UPDATE t2 SET c = c || 'chf', n = n % 2 WHERE n < n
SELECT * FROM t1
INSERT INTO t1 (id, v, name) VALUES (39, NULL, NULL), (13, 1, 'pr')
SELECT id, name, id FROM t1
UPDATE t1 SET v = v - 3, name = NULL WHERE name IS NOT NULL
INSERT INTO t3 (k) VALUES (21), (22), (8)
UPDATE t3 SET s = s || 'vquz' WHERE NOT (NOT (k + 1 >= 3))
SELECT k % 7, s FROM t3 WHERE k + 4 < -35
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -21, 'xan')
INSERT INTO t3 (k, s) VALUES (21, 'cje'), (15, 'q')
DELETE FROM t2 WHERE (c = c) OR (NOT (n > -27))
SELECT v FROM t1 WHERE NOT (NOT (id <> v))
SELECT -13, id - 1, id % 3 FROM t1 WHERE id + 2 > -29
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -41, 'plwm'), (5, 6, 23, 'ekiy'), (0, 5, -17, 'scl')
SELECT n, c, n + 7 AS al2 FROM t2 WHERE b - 3 > -36
SELECT a - 1, a, b FROM t2 WHERE b <> n
SELECT k + 7, k AS al1, s FROM t3
INSERT INTO t1 (id, v, name) VALUES (2, 27, 'toclm'), (21, 36, NULL)
DELETE FROM t2 WHERE c >= c
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (17), (1)
DROP TABLE IF EXISTS t2
COMMIT
BEGIN
SELECT a AS al0, a % 3 AS al1 FROM t2
INSERT INTO t1 (id, v, name) VALUES (24, -1, 'cy'), (21, NULL, 'e')
DROP TABLE IF EXISTS t3
SELECT * FROM t1 WHERE (id <> v) OR ((-29 < 17) AND ('cpsx' || name > 'ziqxc'))
SELECT 7, -34 AS al1, k + 8 FROM t3 WHERE (NOT ('k' || s <> 'mpfj')) OR ((s <= 'r') OR (s = s))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE k * 3 > 12
DELETE FROM t3 WHERE k + 4 < -29
SELECT a - 3 AS al0 FROM t2
DELETE FROM t3 WHERE s < s
INSERT INTO t3 (k, s) VALUES (17, 'hc')
SELECT * FROM t1 WHERE (id + 4 > -20) OR ((name IS NULL) AND (id % -3 <= 25))
COMMIT
BEGIN
UPDATE t1 SET name = 'xc', v = 20 WHERE id > 20
DELETE FROM t3
DELETE FROM t3
DELETE FROM t3
INSERT INTO t3 (k) VALUES (5), (27), (20)
SELECT k - 6, s, s FROM t3 WHERE k = k
UPDATE t2 SET c = c || 'fyv' WHERE c <= c
DELETE FROM t3
UPDATE t2 SET n = n - 4, c = 'xnq'
SELECT a, c FROM t2 WHERE (c <> c) OR (NOT (a - 2 < -49))
INSERT INTO t1 (id, v, name) VALUES (26, 38, 'tp'), (17, 33, 'sdar')
SELECT id, id AS al1, name FROM t1
ROLLBACK
DELETE FROM t1 WHERE ('d' || name > 'c') OR (('mql' < 'k') AND (name || 'capvs' >= 'yhh'))
BEGIN
DELETE FROM t2 WHERE ((c <> c) AND (c < c)) AND (c > c)
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t2 WHERE n >= 46
SELECT id, id FROM t1
COMMIT
INSERT INTO t1 (id, v, name) VALUES (14, NULL, 'uv'), (34, -46, 'dq'), (31, 18, NULL)
BEGIN
UPDATE t1 SET v = 34, name = name || 'lksr' WHERE ((name IS NOT NULL) OR (v % 2 >= -40)) AND ((v <> 33) OR (id + 4 <= 27))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -44, NULL), (1, 4, -44, 'lml'), (1, 0, 24, 'owmnu')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -16, 'uji'), (4, 4, -9, 'axz'), (6, 5, 43, 'j')
COMMIT
SELECT v, id, name FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -16, 'vko')
INSERT INTO t3 (k, s) VALUES (14, 'q'), (12, 'lmikj')
INSERT INTO t1 (id, v, name) VALUES (1, 4, 'y'), (8, -13, 'jumj'), (31, 39, 'vbjbo')
SELECT b FROM t2
DELETE FROM t3
SELECT k FROM t3 WHERE (k = 29) OR (NOT (k = -31))
SELECT k, k AS al1, k FROM t3
INSERT INTO t3 (k, s) VALUES (24, 'pibg'), (20, 'atryl'), (4, 'bjuh')
DELETE FROM t3 WHERE 26 > -38
COMMIT
SELECT k AS al0, s FROM t3 WHERE (s <> s) OR ((s || 'wedug' >= 's') AND ('kz' = 'r'))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1 WHERE id <> -31
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t2
SELECT c, n % 3 AS al1, a FROM t2 WHERE a < -43
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -12, 'kulsv')
UPDATE t1 SET v = v % -3, name = name || 'rztro' WHERE 'vzeid' <= 'yf'
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'ia'), (22, -42, 'bk')
SELECT * FROM t2 WHERE n <> a
UPDATE t3 SET s = s || 'ri' WHERE 'vfl' = 'rk'
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (24)
SELECT s, -3, k FROM t3
SELECT * FROM t3 WHERE k <= k
DROP TABLE IF EXISTS t2
COMMIT
BEGIN
SELECT s FROM t3 WHERE (s <> s) OR ((s <> s) AND (s <= s))
UPDATE t2 SET c = c || 's', n = n + 4 WHERE ('m' = 'ao') OR (b <> n)
INSERT INTO t1 (id, v, name) VALUES (39, -49, 'bz'), (33, -49, 'uqqm')
INSERT INTO t1 (id, v, name) VALUES (10, -40, 'cghd')
SELECT * FROM t2 WHERE c <> c
DELETE FROM t2 WHERE (a + 9 <= 11) OR (c > c)
SELECT name FROM t1 WHERE ((v = id) OR (v IS NOT NULL)) OR ((v IS NULL) AND (v = v))
DELETE FROM t3 WHERE ((k <> -12) AND (k >= k)) OR (NOT (k = k))
COMMIT
BEGIN
UPDATE t2 SET c = 't'
SELECT id AS al0 FROM t1 WHERE 49 <= -17
SELECT name, id FROM t1 WHERE (NOT (id + 7 <> 37)) OR (26 > -26)
UPDATE t2 SET c = NULL, n = n % -3 WHERE ('d' < 'qmj') OR ((n = 3) OR (b <= a))
DELETE FROM t3 WHERE (NOT (k <> k)) AND ((k > 31) OR (s <> s))
COMMIT
SELECT a + 2 AS al0 FROM t2
DELETE FROM t3 WHERE NOT (('hrf' || s <> 'yo') OR (k <> k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, -28, 'ruor'), (25, 13, 'ky')
SELECT * FROM t2 WHERE (c <= c) OR ((a < n) AND (-28 <> -20))
INSERT INTO t1 (id, v, name) VALUES (16, 34, NULL), (25, NULL, 'gljpb')
DELETE FROM t2 WHERE NOT (n + 2 <> -33)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DELETE FROM t1 WHERE name > name
UPDATE t1 SET name = 'hzec', v = v % 7
UPDATE t2 SET n = n - 7 WHERE a > a
SELECT s, k + 1 FROM t3 WHERE k IS NOT NULL
INSERT INTO t3 (k, s) VALUES (6, 'dzl'), (9, 'd'), (28, 'gby')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (28), (3), (5)
SELECT v, id, name FROM t1 WHERE (NOT (id = id)) OR (NOT (name <= 'hcdcn'))
UPDATE t1 SET name = 'jamvg'
DELETE FROM t1 WHERE (id < -20) OR (NOT (id + 8 = -23))
COMMIT
SELECT a + 4 AS al0 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET c = c || 'vkzzk' WHERE ('ylr' || c >= 'dbwdb') OR ((n - 6 = 24) AND ('ihtp' || c > 'az'))
SELECT * FROM t3
SELECT * FROM t3 WHERE (s <= s) OR (k <= k)
INSERT INTO t3 (k, s) VALUES (21, 'gmg')
UPDATE t3 SET s = 'swqs' WHERE -26 <> -25
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 27, 'xcerq'), (6, 3, -22, 'oix'), (4, 2, NULL, 'hepvl')
SELECT n + 4 AS al0 FROM t2 WHERE NOT ((a >= b) OR (a IS NULL))
DELETE FROM t1
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k - 4 FROM t3 WHERE (NOT (k = -34)) OR ((k >= -19) AND (k <= 27))
UPDATE t3 SET s = 'mz' WHERE (NOT (s > s)) AND (NOT (k % 2 <= 44))
UPDATE t1 SET name = name || 'eg' WHERE ((name >= name) OR (v <> 4)) AND (NOT (id >= -44))
SELECT 3 AS al0 FROM t1 WHERE id + 2 > 3
INSERT INTO t3 (k) VALUES (21), (24), (14)
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 18, 'q'), (4, 5, NULL, 'kkgv'), (6, 0, -43, 'klhd')
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (12, 'tr'), (14, 'p'), (6, 'lqp')
INSERT INTO t1 (id, v, name) VALUES (-2, 35, 'rzfrt'), (2, 32, 'qn')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = name || 'xduaf' WHERE name <> name
UPDATE t3 SET s = 'txqc'
DELETE FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, NULL, 'fkmhm'), (5, 6, -33, 'owntw')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (11, 'da'), (29, 'zya'), (12, 'mb')
UPDATE t3 SET s = 'nol' WHERE (s > s) AND (s || 'kvq' > 'plem')
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT s FROM t3
DELETE FROM t2 WHERE NOT ((n + 1 = 37) OR ('q' >= 'uecyx'))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t3 (k, s) VALUES (21, 'lkuya'), (28, 'mcfx'), (1, NULL)
DELETE FROM t3 WHERE 'o' || s >= 'lrdgj'
SELECT * FROM t3 WHERE (s IS NOT NULL) OR (NOT (k >= 11))
UPDATE t1 SET name = name || 'ze' WHERE ((v IS NULL) AND (id % -3 = 27)) OR (name || 'et' >= 'rnvts')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 40, 'ijsdi')
SELECT v, id AS al1, v AS al2 FROM t1 WHERE v >= v
SELECT c, a - 6 FROM t2 WHERE NOT ((b % 3 <= -9) AND (a = b))
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (4, 'ebk'), (26, 'xvdn'), (9, 'vtqu')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
COMMIT
BEGIN
UPDATE t1 SET name = 'lkkut' WHERE (NOT (name > 'ggs')) OR ((name IS NULL) AND (id = -6))
SELECT k, k + 9, k + 3 AS al2 FROM t3 WHERE s = 's'
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 38, 'whgx')
UPDATE t1 SET v = v - 9, name = 'snrv' WHERE NOT (id >= id)
UPDATE t3 SET s = 'gkmnv'
ROLLBACK
BEGIN
INSERT INTO t3 (k) VALUES (23), (11), (9)
UPDATE t1 SET name = name || 'vorw', v = v + 8 WHERE name < name
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (4, -42, NULL), (18, -39, 'kz'), (2, 2, 'lxw')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -41, 'mb'), (6, 5, 26, 'q'), (1, 0, -12, 'hpzj')
UPDATE t2 SET c = c || 'no' WHERE -25 <> 26
DELETE FROM t3 WHERE 'xt' || s <> 'h'
INSERT INTO t1 (id, v, name) VALUES (24, NULL, 'vaks'), (2, 0, 'r')
UPDATE t1 SET name = name || 'rm', v = v % 2 WHERE v IS NOT NULL
UPDATE t3 SET s = s || 'zi'
SELECT * FROM t2
UPDATE t1 SET name = 'r'
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -11, 'glor')
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, NULL, 'zuo'), (4, 0, -6, 'tem'), (0, 0, -3, 'd')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 38, 'n'), (3, 4, 42, NULL), (6, 5, 8, 'zk')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (2, 34, 't'), (-5, NULL, 'v')
SELECT * FROM t3 WHERE s >= s
DROP TABLE t3
SELECT * FROM t2
SELECT * FROM t3 WHERE NOT ((k IS NULL) AND (s >= s))
ROLLBACK
BEGIN
UPDATE t2 SET c = 'bp' WHERE (b + 8 <= 30) OR (b + 4 < -47)
SELECT * FROM t1
COMMIT
BEGIN
SELECT k + 5, k / -3 AS al1, k FROM t3 WHERE NOT (s || 'dyq' < 'rjsqq')
DELETE FROM t3
SELECT id + 1, id + 9 FROM t1 WHERE 'kpish' = 'pbzmg'
UPDATE t2 SET n = -43
SELECT -12, k + 6 AS al1, s FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 26, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 33, 'yir'), (5, 1, NULL, 'yvblw')
SELECT * FROM t2
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (5, 37, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 10, 'xljlg'), (5, 3, -19, 'whcd')
UPDATE t2 SET c = c || 'sfs', n = n % 2 WHERE c > c
UPDATE t2 SET c = 'n'
SELECT * FROM t2 WHERE (NOT (a = n)) OR ((b IS NULL) OR (a >= 28))
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -24, 'k')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 29, 'an'), (5, 4, 46, 'kbdc'), (0, 4, NULL, 'ondsr')
SELECT s FROM t3
SELECT c FROM t2
COMMIT
BEGIN
UPDATE t3 SET s = 'ewa' WHERE k % 2 <> -11
COMMIT
SELECT * FROM t3
BEGIN
DELETE FROM t2 WHERE c = c
SELECT n, a - 4 FROM t2 WHERE a % 2 >= -11
UPDATE t2 SET c = 'xiw'
UPDATE t2 SET n = n % -3, c = 'edt' WHERE n + 2 <= -31
UPDATE t2 SET c = 'i'
DROP TABLE IF EXISTS t3
SELECT b + 1, b + 6 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 5, 'nyn'), (2, 6, NULL, NULL), (4, 5, 47, 'cphri')
INSERT INTO t1 (id, v, name) VALUES (11, NULL, 'y'), (22, 25, 'zfdap')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t2 WHERE c < c
INSERT INTO t3 (k, s) VALUES (11, 'wprud')
SELECT v, v FROM t1 WHERE ((v > -46) AND (22 <> 43)) OR (-2 < -22)
DELETE FROM t3 WHERE k <> -30
DELETE FROM t3 WHERE k = k
INSERT INTO t3 (k, s) VALUES (23, 'z')
INSERT INTO t3 (k) VALUES (13), (2)
SELECT * FROM t1 WHERE name IS NULL
INSERT INTO t1 (id, v, name) VALUES (25, 38, 'zgv'), (25, 11, 'vc'), (2, NULL, 'luinr')
SELECT k % 2 FROM t3 WHERE -24 > -28
UPDATE t2 SET c = c || 'c', n = n + 6 WHERE c <= c
DELETE FROM t2
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -38, 'w'), (0, 3, -12, NULL)
SELECT k AS al0, k, k FROM t3 WHERE ((s IS NOT NULL) OR (k - 1 <> 19)) AND ((s <= s) OR (k + 7 = -24))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'ltil')
INSERT INTO t1 (id, v, name) VALUES (19, -46, 'mzd'), (7, NULL, 'a'), (-3, -3, 'is')
UPDATE t3 SET s = 'uhc' WHERE k = k
SELECT * FROM t3 WHERE k = 34
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'y'
SELECT * FROM t3 WHERE NOT ((s > s) OR (k IS NOT NULL))
UPDATE t1 SET v = v - 6 WHERE id >= 43
SELECT id % 7, id, id FROM t1 WHERE (name || 'jz' = 'kwsos') OR (v + 7 >= -23)
SELECT * FROM t2
UPDATE t3 SET s = 'kzi' WHERE (k - 8 <= 12) OR (NOT (k > -23))
SELECT * FROM t1 WHERE name < name
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (27, 'xgdvq')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'jc'), (4, 0, 27, 'twagg'), (0, 4, -32, 'dxty')
UPDATE t3 SET s = s || 'mxtmb' WHERE NOT (s IS NOT NULL)
SELECT * FROM t1
ROLLBACK
BEGIN
UPDATE t2 SET c = c || 'fs' WHERE NOT ((n IS NOT NULL) OR (a + 6 > 20))
INSERT INTO t3 (k, s) VALUES (13, 'ylvr'), (21, 'ib'), (29, 'yfafa')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 27, 'vf')
UPDATE t3 SET s = 'gqv' WHERE s IS NULL
UPDATE t2 SET n = n % -3, c = c || 'u' WHERE (a IS NOT NULL) OR (c > c)
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 7, NULL), (4, 2, 21, 'p')
INSERT INTO t3 (k) VALUES (29)
INSERT INTO t3 (k) VALUES (9)
INSERT INTO t1 (id, v, name) VALUES (34, -39, 'qlvut'), (20, -39, 'us')
DELETE FROM t1 WHERE v > v
COMMIT
BEGIN
SELECT k, s, k % 7 FROM t3 WHERE s IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k, s) VALUES (4, 't'), (24, 'zxz'), (13, NULL)
UPDATE t1 SET name = 'tgsoo', v = 32 WHERE ('i' = 'rwto') AND (v <= 24)
SELECT k FROM t3
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'yuof'
SELECT * FROM t1 WHERE v IS NOT NULL
COMMIT
DELETE FROM t3 WHERE k * 2 <= -27
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = s || 'jwbc' WHERE ((s <= s) AND (k < 44)) AND (s > s)
INSERT INTO t1 (id, v, name) VALUES (-2, -19, 'erp')
UPDATE t2 SET n = -21, c = c || 'ez' WHERE (NOT (b >= a)) AND (c < c)
SELECT id, id / 2 FROM t1 WHERE (v + 5 < 5) OR (id <= id)
UPDATE t1 SET v = v - 8, name = 'abbas'
UPDATE t2 SET c = c || 'ktk', n = 47
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t1 WHERE (id IS NULL) AND (name || 'dzcm' < 'gitwb')
SELECT n + 5 AS al0, b, c FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (1, 'cryx'), (12, 'rcmch'), (12, 'tkxxz')
UPDATE t3 SET s = s || 'nmptf'
INSERT INTO t3 (k, s) VALUES (4, 'wpen'), (10, 'xbi')
SELECT * FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, 48, 'fq'), (0, 1, -5, 'rqbzl')
DROP TABLE IF EXISTS t3
UPDATE t3 SET s = 'qfjzt'
SELECT v FROM t1 WHERE NOT (id % -3 > -41)
INSERT INTO t3 (k, s) VALUES (30, 'wgch'), (10, 'se')
UPDATE t1 SET name = name || 'cs', v = 22 WHERE (50 > 7) AND (NOT (id + 5 < -20))
SELECT a, b FROM t2
UPDATE t1 SET v = v - 4 WHERE name <> name
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 50, 'gzao'), (5, 0, -25, 'kze'), (3, 6, 41, 'id')
DROP TABLE IF EXISTS t1
BEGIN
INSERT INTO t3 (k, s) VALUES (20, 'iknnw'), (28, 'bt'), (17, 'apqq')
DELETE FROM t1 WHERE ((v IS NULL) AND (name || 'rme' <= 'matsb')) AND (NOT (id + 4 <= 47))
INSERT INTO t3 (k, s) VALUES (15, 'ny'), (4, 'ip'), (15, 'dhg')
UPDATE t2 SET n = 43 WHERE n * 2 >= -41
INSERT INTO t3 (k) VALUES (12)
DELETE FROM t2
SELECT n % -3 FROM t2 WHERE NOT ((n IS NOT NULL) OR (a % 7 < 15))
UPDATE t2 SET n = n - 4 WHERE (a % 7 <> -33) AND ((n >= 22) OR (n IS NULL))
UPDATE t2 SET n = n % -3 WHERE (n + 4 = -31) OR (c || 'a' = 'v')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT v AS al0, 39, id AS al2 FROM t1 WHERE ((v * 2 >= -46) OR (name IS NULL)) OR (name < 'lcz')
INSERT INTO t1 (id, v, name) VALUES (31, -21, 'ylay'), (8, NULL, 'v')
COMMIT
BEGIN
DELETE FROM t1 WHERE (v <> v) OR (NOT (id + 3 >= -24))
SELECT * FROM t2 WHERE ((b + 5 = 23) OR (a % 2 < 0)) AND (c > c)
SELECT k + 8, k FROM t3 WHERE ((k IS NULL) OR (s < s)) OR (s < s)
SELECT 20 AS al0, s FROM t3 WHERE (k IS NULL) AND ((k + 4 = -19) OR (k IS NOT NULL))
SELECT n - 4 FROM t2 WHERE NOT (b >= 37)
DELETE FROM t2 WHERE (NOT (b < 11)) OR (b IS NOT NULL)
COMMIT
INSERT INTO t3 (k) VALUES (15)
BEGIN
SELECT name, id + 5 AS al1 FROM t1 WHERE name <= name
SELECT id FROM t1 WHERE v + 1 < -19
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 42, 'fkb')
UPDATE t2 SET c = 'xrak', n = 29 WHERE (NOT (n >= -14)) AND ((a < b) OR (a * 2 = 0))
DELETE FROM t1 WHERE ((id <= 47) AND (name > 'rkbwg')) AND (v >= id)
SELECT * FROM t3
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -19, 'xgfl')
BEGIN
SELECT k, k AS al1 FROM t3 WHERE 'oowxg' >= 'sv'
INSERT INTO t1 (id, v, name) VALUES (16, 10, 'va'), (27, -5, NULL)
INSERT INTO t1 (id, v, name) VALUES (7, -27, 'c'), (18, -3, 'yy')
INSERT INTO t3 (k) VALUES (12)
UPDATE t1 SET v = 23, name = 'mjs' WHERE ((name IS NULL) OR (v + 2 <= -4)) OR (name || 'zz' < 'mnfmt')
INSERT INTO t3 (k, s) VALUES (4, 'jq')
SELECT n, c FROM t2 WHERE c <= c
SELECT v AS al0 FROM t1
UPDATE t3 SET s = s || 'nl'
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, 47, 'g'), (5, 2, NULL, 'cyvq'), (2, 3, -5, 'swhpy')
UPDATE t1 SET name = name || 'a' WHERE v IS NULL
SELECT c, c FROM t2 WHERE (b + 4 >= -29) OR (-26 <> 37)
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, 'ufp'), (5, 1, 46, 'g')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT name, v AS al1, id FROM t1 WHERE NOT (NOT (v > 1))
UPDATE t1 SET v = v + 5, name = name || 'j'
INSERT INTO t3 (k, s) VALUES (19, 'y'), (3, 'hz')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE 17 <> 36
SELECT c, n FROM t2
INSERT INTO t1 (id, v, name) VALUES (37, 39, NULL), (5, -47, 't'), (20, -47, 'w')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT * FROM t2 WHERE b * 3 < -26
UPDATE t1 SET name = name || 'kjjl', v = v - 8 WHERE v > 19
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v % 2 WHERE NOT (NOT (id - 6 <> -29))
INSERT INTO t3 (k, s) VALUES (7, 'hss'), (16, 'vsgd'), (20, 'i')
SELECT k FROM t3
INSERT INTO t3 (k, s) VALUES (22, 'mcq')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b % 3 AS al0 FROM t2 WHERE ((b <= a) OR (a IS NOT NULL)) OR (NOT ('o' > 'q'))
SELECT * FROM t3 WHERE s <> 'qkoqo'
INSERT INTO t3 (k, s) VALUES (15, 'yoezh')
UPDATE t1 SET name = name || 'nfy' WHERE (NOT (name > name)) OR ((id <> v) OR (id >= v))
SELECT v FROM t1 WHERE (v IS NOT NULL) OR ((name > name) AND (v > v))
INSERT INTO t1 (id, v, name) VALUES (29, -24, 'z'), (18, 48, 'r'), (24, NULL, 'mez')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (33, 12, 'iv')
SELECT * FROM t2
UPDATE t1 SET v = v + 5 WHERE (v > v) OR (v > v)
BEGIN
SELECT c, n FROM t2
INSERT INTO t3 (k) VALUES (5)
UPDATE t3 SET s = 'gx'
SELECT s FROM t3 WHERE s IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 7, 'oabh')
UPDATE t3 SET s = 'r' WHERE (k IS NULL) AND ('m' || s = 'dbb')
COMMIT
INSERT INTO t3 (k, s) VALUES (2, 'javp')
INSERT INTO t3 (k, s) VALUES (21, 'cfc'), (4, 'nljf')
BEGIN
UPDATE t1 SET name = name || 'wt' WHERE name >= name
INSERT INTO t1 (id, v, name) VALUES (9, -9, 'vijyt'), (12, -41, 'i')
DELETE FROM t3 WHERE (k IS NULL) OR (k = 18)
INSERT INTO t3 (k) VALUES (0), (23), (2)
UPDATE t1 SET v = v - 9 WHERE v < 41
COMMIT
BEGIN
SELECT s, k % -3 AS al1 FROM t3 WHERE k = 0
UPDATE t2 SET n = n % -3 WHERE NOT ((b < b) AND (n = -8))
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 22, 'oa')
SELECT v, name FROM t1 WHERE id < -37
INSERT INTO t1 (id, v, name) VALUES (29, 40, 'yqkm'), (33, 15, 'bjbpp'), (33, -48, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -42, 'hx'), (3, 2, NULL, 'ptfwh')
INSERT INTO t3 (k, s) VALUES (14, 'andvp')
INSERT INTO t3 (k, s) VALUES (2, 'w'), (26, 'zt'), (30, 'tbbk')
SELECT a - 3 FROM t2 WHERE NOT (n % 2 = 17)
UPDATE t3 SET s = 'rjxd' WHERE (NOT (k >= k)) OR ((k <= 14) OR (k IS NOT NULL))
DELETE FROM t1 WHERE 'dl' <> 'wm'
UPDATE t2 SET c = 'xk', n = n % 7 WHERE n <= -48
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE NOT (NOT (v * 3 = -11))
SELECT name FROM t1
INSERT INTO t1 (id, v, name) VALUES (11, -40, 'dv'), (-1, -25, 'ssc'), (33, -41, 'ff')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (21, 'ztupj'), (19, 'ratg'), (22, 'chuks')
UPDATE t2 SET n = n + 2, c = c || 'akg' WHERE n <= -24
SELECT k, k % 2, -45 FROM t3
INSERT INTO t1 (id, v, name) VALUES (10, -29, 'ppxkt'), (3, -14, 'd')
INSERT INTO t3 (k) VALUES (14), (20), (0)
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t1 WHERE (name = name) AND (id * 2 = 6)
SELECT id FROM t1
SELECT * FROM t3
COMMIT
SELECT * FROM t3 WHERE s <= s
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT n FROM t2 WHERE c IS NOT NULL
DELETE FROM t3 WHERE k > k
SELECT n AS al0, a FROM t2 WHERE NOT (c < 'vt')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET n = n % 7
SELECT * FROM t3 WHERE k IS NULL
INSERT INTO t1 (id, v, name) VALUES (0, 29, 'ozz'), (28, -8, 'qgxbs'), (-3, 3, 'rtp')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE (NOT (b - 1 <> 19)) OR (b % 2 > 19)
SELECT c FROM t2 WHERE (c || 'clv' <= 'xzl') AND ((a % 3 > 31) OR (a <> 22))
INSERT INTO t1 (id, v, name) VALUES (5, 2, NULL)
SELECT v + 4 FROM t1 WHERE name <= name
INSERT INTO t1 (id, v, name) VALUES (1, 28, 'erjt'), (-3, 35, 'pljx')
SELECT * FROM t1
SELECT v, name FROM t1 WHERE (NOT (id + 4 <> 9)) OR (name = name)
INSERT INTO t3 (k, s) VALUES (8, 'v'), (9, 'jzjm'), (10, 'itoqg')
COMMIT
BEGIN
DELETE FROM t3 WHERE 'k' < 'uupnq'
SELECT * FROM t1
ROLLBACK
BEGIN
SELECT s FROM t3
INSERT INTO t1 (id, v, name) VALUES (28, 18, 'cvav')
UPDATE t2 SET c = 'lyvgi' WHERE NOT (c || 'avzh' = 'jmkq')
UPDATE t2 SET c = c || 'ego' WHERE c <> c
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT s FROM t3 WHERE (k - 9 <= 13) OR (k <> -5)
DELETE FROM t1 WHERE NOT (name <= 'tzkqt')
DELETE FROM t2 WHERE (n IS NOT NULL) OR ((c IS NOT NULL) OR (n <= 45))
UPDATE t2 SET n = n % 3, c = 'zhqa' WHERE NOT ((c < c) AND (a > b))
DELETE FROM t1 WHERE name < name
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, NULL, 'sg'), (1, 0, 16, 'q')
INSERT INTO t1 (id, v, name) VALUES (4, NULL, 'fidf'), (16, -10, 'zaogl')
SELECT v, id FROM t1 WHERE NOT ((v <> id) OR (name >= name))
UPDATE t2 SET n = n % 3 WHERE a >= -35
COMMIT
BEGIN
UPDATE t3 SET s = s || 'ybhra' WHERE ((s <> s) AND (k IS NOT NULL)) AND (NOT (s IS NULL))
INSERT INTO t1 (id, v, name) VALUES (14, -9, 'ey'), (34, NULL, 'h')
INSERT INTO t1 (id, v, name) VALUES (29, NULL, 'jus'), (29, -14, 'w'), (22, -7, 'enfh')
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 12, 'fjt')
UPDATE t2 SET n = -26 WHERE ((n >= -17) AND (c <= c)) AND ('hkbwa' || c > 'hu')
UPDATE t2 SET c = c || 'kosym' WHERE c || 'mxbrs' <> 'w'
SELECT c FROM t2 WHERE ((c <= c) AND (b * 2 > 11)) OR (b >= a)
SELECT k AS al0, k / 2 FROM t3 WHERE k - 5 > -45
SELECT id / -3, id, id + 4 AS al2 FROM t1 WHERE name <> name
INSERT INTO t1 (id, v, name) VALUES (12, 33, NULL)
COMMIT
BEGIN
SELECT * FROM t3 WHERE s > s
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -27, 'x')
SELECT c, n AS al1 FROM t2
SELECT k, k - 2 AS al1 FROM t3 WHERE (s <> s) OR (k < k)
UPDATE t2 SET c = c || 'avspg', n = n - 7
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (8, 50, 'j')
SELECT k AS al0 FROM t3
ROLLBACK
DROP TABLE t2
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET n = n % 7, c = 'uv' WHERE (NOT (n <> 0)) AND (c IS NULL)
SELECT name FROM t1
UPDATE t3 SET s = 'i' WHERE (k <> -34) AND (s < s)
SELECT * FROM t2
UPDATE t2 SET c = c || 'uvzx'
DELETE FROM t1 WHERE (('nosdd' || name <> 'gcfg') OR (name <> 'q')) OR ('ag' || name <= 'xjfu')
COMMIT
BEGIN
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (28, 48, NULL)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t1 WHERE (id * 3 >= 26) AND (v > id)
SELECT k, k - 7 AS al1, k AS al2 FROM t3 WHERE k % -3 = -37
INSERT INTO t1 (id, v, name) VALUES (30, NULL, 'hsl')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t1 (id, v, name) VALUES (5, NULL, 'pn'), (30, -11, 'swzz'), (3, 41, 'hyr')
COMMIT
BEGIN
SELECT name, 10 FROM t1 WHERE ((name || 'd' > 'lk') OR (id + 6 <> 37)) AND ((v < v) OR (name IS NOT NULL))
SELECT k, k FROM t3 WHERE k IS NOT NULL
DELETE FROM t2 WHERE a <= a
SELECT * FROM t2 WHERE n > a
DROP TABLE IF EXISTS t2
SELECT * FROM t1 WHERE (NOT (id >= id)) OR (NOT (name > name))
ROLLBACK
BEGIN
DELETE FROM t1 WHERE v >= v
COMMIT
BEGIN
UPDATE t1 SET name = name || 'm', v = v % 2
SELECT * FROM t3 WHERE (s || 'xnlt' >= 'v') AND (NOT (k <= -24))
DELETE FROM t1 WHERE NOT (NOT (v <= 31))
UPDATE t2 SET c = c || 'm', n = n + 9 WHERE (n <> 47) OR ((n <= n) AND (n + 7 = 11))
SELECT * FROM t3 WHERE k > k
UPDATE t2 SET n = n + 3 WHERE NOT (b <= -27)
UPDATE t2 SET c = 'qthbf', n = -18 WHERE (NOT (n + 5 < 27)) OR ((a < 19) AND (c > c))
SELECT b, -22, n AS al2 FROM t2 WHERE ((n = -3) OR (n <> n)) OR (NOT (a = -25))
SELECT v FROM t1
SELECT k, k, k FROM t3 WHERE s >= s
SELECT id + 6 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, a - 9 AS al1 FROM t2
UPDATE t3 SET s = s || 'dpqk' WHERE NOT (k % 2 >= 29)
UPDATE t2 SET c = c || 'ewvu', n = n % 3 WHERE a >= a
SELECT * FROM t1 WHERE id < v
UPDATE t3 SET s = 'uci' WHERE ((s <= s) OR (s <= s)) AND (NOT (k - 5 <= -32))
SELECT s, s, s FROM t3 WHERE s >= s
INSERT INTO t1 (id, v, name) VALUES (26, 35, 'thcp'), (5, -24, 'yirnx'), (-3, NULL, 'icluj')
DELETE FROM t1 WHERE v <= id
INSERT INTO t1 (id, v, name) VALUES (23, -12, 'p')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE k = k
SELECT * FROM t1 WHERE v <> id
UPDATE t2 SET n = n + 7 WHERE a <> 10
INSERT INTO t1 (id, v, name) VALUES (21, 31, 'm'), (24, 7, 'lfqkz'), (18, 23, 'vn')
SELECT v FROM t1 WHERE name <= 'ij'
COMMIT
SELECT k, k FROM t3
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (21, -44, 'nu')
BEGIN
UPDATE t3 SET s = s || 'jh' WHERE 'yoy' || s < 'wxpa'
DELETE FROM t1 WHERE (v + 3 > 6) OR (name IS NOT NULL)
DELETE FROM t1 WHERE ((v < 33) OR (v - 9 <> -26)) OR ((v - 5 = 37) AND (21 <= -7))
DELETE FROM t2 WHERE c > c
SELECT id + 3, v - 7, name FROM t1 WHERE (id <= -3) AND (name = name)
DELETE FROM t3 WHERE ((k + 3 < -36) OR (s IS NOT NULL)) AND ((s IS NOT NULL) OR (s || 'f' = 'cei'))
SELECT * FROM t2 WHERE 'pjjv' || c = 'yaz'
SELECT n % 7 FROM t2 WHERE 'ajh' > 'znbih'
UPDATE t2 SET c = 'i', n = n - 8
UPDATE t1 SET name = name || 'i', v = v % 7
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 33, 'gidh'), (4, 1, -40, 'pqmr')
INSERT INTO t3 (k, s) VALUES (2, 'mpg'), (19, 'pn'), (25, 'z')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b + 9, c, n FROM t2 WHERE n + 1 <= -18
INSERT INTO t3 (k, s) VALUES (23, NULL)
SELECT s, s FROM t3 WHERE (s > s) AND (s > 'di')
INSERT INTO t3 (k, s) VALUES (10, 'z')
SELECT * FROM t3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (5, 35, NULL), (19, -21, 'pf'), (11, 30, NULL)
INSERT INTO t3 (k, s) VALUES (5, 'appx'), (14, 'pv'), (18, 'johlp')
INSERT INTO t1 (id, v, name) VALUES (5, 13, NULL)
DELETE FROM t1 WHERE id * 2 <= 36
UPDATE t2 SET c = 'lznyx', n = n % -3 WHERE (c <= c) AND (a = -46)
INSERT INTO t1 (id, v, name) VALUES (35, -6, 'q'), (15, 9, 'xnfav')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -12, 'xc')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (1)
SELECT * FROM t3 WHERE 'egjyv' || s > 'ytb'
DELETE FROM t3 WHERE NOT (k IS NULL)
COMMIT
INSERT INTO t3 (k) VALUES (10), (11), (29)
SELECT k, s, k / 3 FROM t3 WHERE s > s
BEGIN
INSERT INTO t1 (id, v, name) VALUES (35, 6, NULL), (20, -16, 'trj')
DELETE FROM t3 WHERE k < k
INSERT INTO t3 (k, s) VALUES (27, 'a'), (26, 'v'), (23, 'dz')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, -36, 'so'), (6, 2, 5, 'lar')
DELETE FROM t1 WHERE ((id * 3 > 32) OR (id < id)) OR (id <= v)
SELECT k, k / 3, k FROM t3 WHERE k <= k
SELECT k / 3 AS al0, k / 7 AS al1, k FROM t3
SELECT id - 1 AS al0, v, name FROM t1 WHERE v < id
UPDATE t1 SET name = name || 'gbnuc', v = -37 WHERE name >= name
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT id + 7 AS al0, id FROM t1 WHERE name = name
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t3 WHERE ((k < 44) OR (k <> k)) AND ((k <> 24) OR (k * 3 = -48))
UPDATE t1 SET name = 'ofhrb' WHERE v + 3 <= 9
DELETE FROM t1 WHERE (NOT (name || 'cpq' <= 'qbjvj')) AND (NOT (-43 <> 24))
DELETE FROM t1 WHERE id >= id
INSERT INTO t1 (id, v, name) VALUES (33, -23, 'qwvr')
SELECT * FROM t1 WHERE (id % 2 <= 34) AND (name < name)
DELETE FROM t3 WHERE NOT (s <> s)
INSERT INTO t1 (id, v, name) VALUES (0, 48, 'nqp'), (36, 23, NULL), (2, -24, 'b')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (31, 28, 'myu')
UPDATE t3 SET s = s || 'lo' WHERE k + 6 <> -39
BEGIN
INSERT INTO t1 (id, v, name) VALUES (17, -8, 'nke')
UPDATE t2 SET c = c || 'ctcu', n = 47 WHERE (b = n) OR (n >= -12)
UPDATE t1 SET v = v - 8, name = name || 'zj' WHERE id <= v
SELECT s FROM t3 WHERE ((21 <> 47) OR (s >= 'yrs')) AND (-39 >= 37)
SELECT id AS al0 FROM t1 WHERE v = v
SELECT k % 2 AS al0 FROM t3 WHERE (k <> k) OR (s > s)
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = n + 9 WHERE c || 'u' >= 'rc'
SELECT * FROM t3
SELECT name FROM t1 WHERE v = 11
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -8, 'ltit'), (2, 0, NULL, 'zc')
INSERT INTO t3 (k, s) VALUES (20, 'g'), (17, 'aq')
INSERT INTO t1 (id, v, name) VALUES (8, 11, 'yht'), (19, NULL, 'xqh')
SELECT k AS al0, k + 4 FROM t3
INSERT INTO t1 (id, v, name) VALUES (31, -39, 'rztf')
COMMIT
SELECT name, name, name FROM t1 WHERE v IS NULL
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -29, 'vdyyo'), (2, 3, -17, 'covf')
SELECT * FROM t1 WHERE (name <> name) AND (id <= v)
INSERT INTO t1 (id, v, name) VALUES (15, -12, 'wk')
DELETE FROM t1 WHERE NOT ((name = name) AND (name = name))
SELECT k, -14 AS al1, s FROM t3 WHERE (k * 2 >= 4) OR (s > s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
DROP TABLE IF EXISTS t1
SELECT k + 9 FROM t3 WHERE NOT ((s = s) OR (k <= k))
SELECT * FROM t2
SELECT b FROM t2
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET c = 'mowa' WHERE ((c >= c) OR (b <= a)) AND ((n < b) AND (c IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, NULL, NULL), (6, 0, -10, NULL), (1, 0, -44, 'cfzrl')
INSERT INTO t1 (id, v, name) VALUES (32, NULL, 'pbs'), (-1, 28, 'jowon')
INSERT INTO t3 (k) VALUES (28), (22)
INSERT INTO t3 (k) VALUES (27), (27)
SELECT k, k / 2, s FROM t3 WHERE k < k
COMMIT
SELECT * FROM t3 WHERE NOT (s < s)
BEGIN
UPDATE t3 SET s = 'ezhn' WHERE ((k + 9 = -36) OR (s < 'qnhz')) AND (-50 <> 46)
SELECT name, id % 3 FROM t1
INSERT INTO t3 (k, s) VALUES (27, 'asfh'), (29, 'h')
INSERT INTO t2 (a, b, n, c) VALUES (1, 2, NULL, 'nn'), (6, 5, 8, 'pem'), (4, 4, 28, 'mkfi')
SELECT * FROM t3
SELECT a, b, a FROM t2 WHERE (n < 10) AND (NOT (c IS NOT NULL))
UPDATE t2 SET c = c || 'kp', n = n % 3
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
DELETE FROM t3 WHERE k IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (0, 43, 'm')
UPDATE t2 SET c = c || 'fwrd', n = n - 9
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -28, 'ev'), (0, 3, 29, NULL), (0, 6, 14, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (26, -11, 'vibvj'), (36, 13, 'c')
BEGIN
DELETE FROM t3 WHERE ((k = -44) OR (k IS NULL)) OR (k < -19)
DROP TABLE t3
COMMIT
UPDATE t3 SET s = s || 'cbxf' WHERE k > -12
BEGIN
SELECT s, k % -3 AS al1 FROM t3 WHERE NOT (s < 'um')
SELECT * FROM t2 WHERE (NOT (b <> b)) OR (b IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 22, 'eg')
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 14, 'm'), (1, 3, 35, 'ppktp'), (5, 6, -5, 'crqsf')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -23, NULL), (6, 0, 17, 'cajm')
UPDATE t2 SET c = 'tfyg', n = n % 2 WHERE 'vudn' >= 'edkek'
INSERT INTO t1 (id, v, name) VALUES (33, -27, 'tcz'), (38, -44, 'ozgd')
COMMIT
INSERT INTO t1 (id, v, name) VALUES (17, -9, 'yqe'), (26, -29, 'wewcc')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 15, 'qqu'), (1, 6, NULL, 'lqzwc')
BEGIN
UPDATE t2 SET n = n % 2 WHERE n <= 24
SELECT k FROM t3 WHERE ((k <> -33) AND (k <> k)) AND (NOT (k % 3 > -15))
INSERT INTO t3 (k) VALUES (24), (21)
DELETE FROM t2 WHERE NOT (c <> c)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE (name >= name) OR (NOT (id >= v))
UPDATE t3 SET s = 'lita' WHERE k <= k
DROP TABLE t2
INSERT INTO t1 (id, v, name) VALUES (36, 15, 's')
INSERT INTO t1 (id, v, name) VALUES (4, -15, 'qdk'), (6, -10, 'lq'), (24, 37, 'ad')
UPDATE t1 SET v = v + 8, name = name || 'ns'
INSERT INTO t3 (k, s) VALUES (6, 'jujzs'), (26, 'm'), (28, 'aiaii')
UPDATE t3 SET s = s || 'hkera'
ROLLBACK
BEGIN
DROP TABLE IF EXISTS t2
SELECT k % -3, s FROM t3 WHERE s IS NULL
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DROP TABLE IF EXISTS t2
SELECT * FROM t3
INSERT INTO t3 (k, s) VALUES (17, 'hgxr')
SELECT 4, a, c FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 40, 'muybt'), (2, 3, 2, 'flobb')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -48, 'duw')
UPDATE t2 SET c = c || 'o', n = n % -3
INSERT INTO t1 (id, v, name) VALUES (-5, 0, 'k'), (28, -45, NULL), (19, 39, 'sydy')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = c || 'pkq', n = n % -3 WHERE NOT (NOT (c <= c))
DELETE FROM t1 WHERE NOT (NOT (v - 8 = 41))
INSERT INTO t1 (id, v, name) VALUES (8, 10, 'kwiu'), (13, -35, NULL), (35, -2, 'bezvq')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (27), (6), (26)
SELECT name, id FROM t1 WHERE NOT ((v <> id) OR (v - 3 <= -29))
DELETE FROM t1 WHERE id >= v
INSERT INTO t1 (id, v, name) VALUES (34, 34, 'cz')
SELECT * FROM t3 WHERE (NOT (k > k)) AND (k IS NOT NULL)
SELECT * FROM t3 WHERE (k >= 10) OR (s >= s)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -39, 'jl'), (3, 3, 33, 'yeuz')
UPDATE t2 SET n = n - 2, c = c || 'y' WHERE ((n < a) OR (c < c)) OR ('nd' < 'ey')
UPDATE t2 SET n = n % -3 WHERE (b * 2 = -43) OR ((n + 1 < 38) AND (a + 7 < -43))
COMMIT
INSERT INTO t3 (k, s) VALUES (7, 'beeow'), (16, 'n'), (29, 'qdff')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 29, 'il'), (6, 1, -46, 'fd')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT k FROM t3 WHERE (k <= -28) OR (s <= s)
UPDATE t1 SET name = name || 'nry', v = v - 5 WHERE NOT (NOT (v + 8 >= -16))
UPDATE t1 SET name = name || 'ijw', v = v - 7 WHERE (NOT (id * 2 <= -38)) OR ('du' <= 'pkw')
SELECT * FROM t3 WHERE k % 2 < -30
DELETE FROM t3 WHERE (k * 2 < 28) OR (k % -3 <= -50)
UPDATE t1 SET name = name || 'alv' WHERE ((name <= name) AND (name <= name)) AND (id * 3 >= 39)
SELECT * FROM t3 WHERE (-33 < -27) OR ((s >= s) OR (k > k))
COMMIT
BEGIN
UPDATE t3 SET s = 'ppw' WHERE k <= k
UPDATE t2 SET c = c || 'd' WHERE (NOT (c >= c)) AND (b + 4 > 46)
COMMIT
UPDATE t3 SET s = s || 'krq' WHERE k < 33
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT s, -7 FROM t3 WHERE ((s > s) AND ('wlf' > 'vc')) AND (NOT (k >= k))
INSERT INTO t1 (id, v, name) VALUES (33, 3, 'hd'), (14, -34, 'jxlsw'), (14, -16, 'c')
SELECT * FROM t3 WHERE 'ltq' || s <> 'doe'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (18, -17, 'f'), (20, -6, 'g')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 48, 'hrxdd'), (1, 1, -36, 'e'), (2, 0, 33, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
UPDATE t2 SET c = c || 'oosxw', n = 32 WHERE a < b
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -37, 'dk')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 28, 'gju'), (5, 3, 31, 'r')
DELETE FROM t2 WHERE ((n + 1 <= 50) AND (c || 'awcy' <= 'f')) AND ((a < -16) OR (a > b))
UPDATE t2 SET n = -45, c = 'irv' WHERE c <> c
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 49, 'k'), (6, 6, 0, 'iagg'), (0, 6, 15, 'erpx')
DELETE FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 5, NULL, 'izw')
UPDATE t1 SET name = name || 'xuj', v = v + 1
INSERT INTO t3 (k, s) VALUES (21, 'dkxpe'), (4, 'ln')
DELETE FROM t3 WHERE NOT (k > k)
INSERT INTO t3 (k) VALUES (9)
SELECT c FROM t2 WHERE n <> -37
SELECT id, name FROM t1 WHERE (NOT (id <= 16)) AND (name <> name)
SELECT v FROM t1 WHERE v - 4 <= -50
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'lys'), (19, NULL, 'qf'), (21, NULL, 'g')
INSERT INTO t3 (k, s) VALUES (15, 'p')
SELECT * FROM t2
DELETE FROM t2 WHERE c || 'xxx' < 'qstl'
ROLLBACK
SELECT a FROM t2 WHERE c < c
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t1 WHERE id <= 14
COMMIT
SELECT id + 2 FROM t1 WHERE v + 5 >= -8
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT name FROM t1 WHERE name IS NULL
SELECT id, name FROM t1 WHERE id < -31
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, -32, 's'), (30, 42, 'jdx'), (17, -43, 't')
INSERT INTO t3 (k) VALUES (14), (11)
COMMIT
BEGIN
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (31, NULL, 'nxfea'), (16, -20, 'zzm')
DROP TABLE IF EXISTS t2
DELETE FROM t3
UPDATE t3 SET s = 'naa' WHERE s >= 'krd'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (23, NULL), (30, 'ujxn')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k, s) VALUES (16, 'ez'), (25, 'bff'), (12, 'fy')
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -3, 'z')
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 21, 'li'), (4, 3, 26, 'okpy'), (0, 1, NULL, NULL)
SELECT v + 6, -4 AS al1 FROM t1 WHERE (NOT (v > v)) OR (v - 6 <> 27)
UPDATE t2 SET n = -43, c = c || 'ysy' WHERE (b < 30) OR (c >= c)
INSERT INTO t3 (k, s) VALUES (8, 'nh')
DELETE FROM t1 WHERE ((name <= name) AND (name = name)) OR ((v <> 13) AND (id >= v))
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-4, 40, 'il'), (25, -14, 'rf')
DELETE FROM t3 WHERE k <= k
DELETE FROM t2 WHERE n % -3 <= 31
UPDATE t3 SET s = 'fbk' WHERE 'inpip' <= 'e'
INSERT INTO t3 (k) VALUES (2), (17), (27)
COMMIT
BEGIN
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (14, 'q'), (14, 'a'), (20, NULL)
INSERT INTO t3 (k, s) VALUES (29, 'f'), (17, 'twtqn'), (13, 'ltn')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t1 WHERE name <= name
SELECT s, k + 2 FROM t3 WHERE ((k >= k) AND (s IS NULL)) AND ((k >= 23) OR (k >= -10))
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, -35, NULL), (1, 4, 27, 'wacjh'), (3, 6, 18, 'nas')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (9, 'owbm'), (0, 'sz'), (16, NULL)
SELECT s, 23 AS al1 FROM t3 WHERE k - 1 <= -44
INSERT INTO t3 (k) VALUES (27)
ROLLBACK
INSERT INTO t1 (id, v, name) VALUES (15, -35, 'ou'), (30, 14, 'nvcu'), (-1, NULL, NULL)
BEGIN
SELECT b, n + 7 AS al1 FROM t2 WHERE (NOT (b <= a)) AND (c <= c)
SELECT * FROM t1 WHERE ((name >= name) OR (name < name)) OR ((v - 5 <= 33) OR (name <= name))
INSERT INTO t3 (k, s) VALUES (24, 'yucs'), (8, NULL)
UPDATE t2 SET c = 'jb', n = n + 9
UPDATE t1 SET v = v - 3, name = name || 'dj' WHERE v % 7 >= -49
SELECT * FROM t1 WHERE v % 3 <> 29
INSERT INTO t1 (id, v, name) VALUES (25, 8, NULL), (-1, -49, NULL), (22, 33, 'kysl')
INSERT INTO t1 (id, v, name) VALUES (-5, -2, 't')
SELECT id + 4 AS al0, v, name FROM t1
INSERT INTO t1 (id, v, name) VALUES (20, NULL, 'yzz')
UPDATE t2 SET n = 6 WHERE c < c
ROLLBACK
BEGIN
UPDATE t1 SET v = v + 6, name = 'lustr' WHERE id < id
SELECT * FROM t2 WHERE 'li' <> 'tvzef'
DELETE FROM t2 WHERE b IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -11, 'xza')
INSERT INTO t1 (id, v, name) VALUES (14, NULL, NULL), (26, -34, 'me')
SELECT id + 4 AS al0, v AS al1 FROM t1 WHERE id + 4 >= 27
COMMIT
BEGIN
SELECT -8, s FROM t3 WHERE NOT ((s <= 'b') OR (s >= s))
SELECT id AS al0 FROM t1
SELECT * FROM t2 WHERE (n >= n) OR (b IS NULL)
INSERT INTO t3 (k, s) VALUES (30, 'fgco'), (3, 'vtby'), (17, 'ddtbu')
SELECT b FROM t2
COMMIT
BEGIN
SELECT * FROM t2 WHERE 'vqilr' || c = 'klfqy'
UPDATE t3 SET s = 'kig'
UPDATE t2 SET c = 't' WHERE ('v' || c <> 'd') OR ((c IS NOT NULL) AND (a + 6 >= -5))
SELECT n % -3 FROM t2 WHERE ((n IS NOT NULL) AND (c >= c)) OR (NOT (n * 3 > -10))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k) VALUES (9)
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -43, 'dol'), (5, 4, 7, 'fgsn'), (5, 0, 39, 'fut')
SELECT v / 7 AS al0 FROM t1 WHERE ((24 <> -7) OR (v > id)) AND (NOT (id IS NULL))
SELECT k AS al0, s FROM t3
UPDATE t3 SET s = 'zhw' WHERE (('p' || s >= 'hj') OR (k < k)) OR ((k <> 27) AND (k - 2 >= -19))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, NULL, 'cpge')
UPDATE t3 SET s = 'xba'
UPDATE t1 SET name = 'x', v = v - 9 WHERE ((name IS NULL) OR (id <> v)) OR ((-10 > -36) OR (id IS NOT NULL))
INSERT INTO t1 (id, v, name) VALUES (23, -50, 'cky')
SELECT s FROM t3
DELETE FROM t3
COMMIT
DELETE FROM t1
BEGIN
UPDATE t2 SET n = n + 1
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
UPDATE t1 SET v = v + 5
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -37, 'kqkq'), (4, 3, NULL, NULL)
SELECT b, a + 2, c FROM t2 WHERE 21 <> 7
SELECT a, b FROM t2 WHERE NOT (-29 <= -32)
SELECT c, n + 9 AS al1 FROM t2 WHERE ((b < 40) AND (a = 2)) OR ('umldp' <= 'cj')
SELECT * FROM t3 WHERE NOT (s = s)
UPDATE t1 SET v = -40, name = 'a'
UPDATE t2 SET c = 'c', n = n % 2
COMMIT
BEGIN
SELECT n % 3 AS al0, c FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k) VALUES (18), (6), (10)
INSERT INTO t3 (k, s) VALUES (24, 'g')
SELECT v % 7 AS al0 FROM t1 WHERE ((id <> id) AND (id = id)) AND (v <> id)
SELECT v + 4 AS al0 FROM t1
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (17, 'sh'), (2, 'crqmy')
ROLLBACK
BEGIN
DELETE FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, NULL), (1, 2, NULL, 'r')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET v = v % 2, name = name || 'jixoz' WHERE NOT ((v <> id) AND (id % 3 < 4))
SELECT * FROM t1
UPDATE t2 SET n = n - 8 WHERE ((b IS NULL) OR (c > c)) OR ('ufgad' <> 'tn')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k, s) VALUES (24, 'cryq')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-1, -26, 'lmyis')
COMMIT
UPDATE t2 SET n = 35, c = 'kfvu'
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (2, 't'), (1, 'da')
COMMIT
BEGIN
UPDATE t2 SET c = 'puhk' WHERE c = c
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT -44 FROM t3 WHERE NOT (NOT (s < s))
SELECT * FROM t2 WHERE b IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (-2, -26, 'wk')
UPDATE t2 SET n = -44 WHERE (b = 33) OR (NOT (a = 47))
SELECT b, b, n FROM t2 WHERE NOT (NOT (-46 > 21))
SELECT b FROM t2
SELECT n FROM t2 WHERE (('lgon' <> 'jaej') OR (n - 6 >= -19)) AND ((a - 1 > 12) OR (a > a))
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'cswiz')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT id - 6 FROM t1 WHERE 9 < -43
DELETE FROM t3 WHERE (k - 9 <= -48) AND ((k <= -15) OR ('o' <> 'ibbh'))
DROP TABLE IF EXISTS t3
SELECT name FROM t1
DELETE FROM t1 WHERE NOT (NOT (v % 2 >= 29))
DELETE FROM t2 WHERE b + 4 <> -17
UPDATE t1 SET name = name || 'wn' WHERE v % -3 >= 50
SELECT * FROM t1 WHERE ('zxe' || name <> 'rea') OR (v = 29)
SELECT n - 8 AS al0, n, n FROM t2 WHERE (c >= 'wt') AND ((c IS NULL) OR (a < n))
INSERT INTO t1 (id, v, name) VALUES (20, 21, 'qfy')
SELECT * FROM t2 WHERE (NOT (b < n)) AND (b < a)
COMMIT
BEGIN
DELETE FROM t3
UPDATE t2 SET n = -47, c = c || 'q' WHERE ('x' = 'pv') OR (NOT (a * 2 = 44))
DELETE FROM t1 WHERE (id < v) OR ((-37 > -18) OR (id <> -43))
UPDATE t3 SET s = s || 'oah' WHERE s IS NULL
DELETE FROM t2
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
ROLLBACK
UPDATE t1 SET name = 'vi', v = 32
BEGIN
UPDATE t1 SET name = name || 'aql' WHERE id IS NULL
SELECT a, 16 AS al1 FROM t2 WHERE 'rg' || c < 'jtg'
SELECT name, v - 1 AS al1, v % 7 AS al2 FROM t1 WHERE NOT (v >= v)
DELETE FROM t1 WHERE ((v > id) OR (id < id)) OR (NOT (v IS NULL))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, -3, 'oek'), (2, 5, -5, 'n'), (2, 6, 36, NULL)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'gfyc'), (3, 1, 29, 'qlab'), (3, 2, -11, 'jx')
SELECT k + 3, s, s FROM t3 WHERE k % 7 <= -28
SELECT a, b / 2 FROM t2 WHERE c || 'nbm' > 'as'
SELECT v / 3 AS al0, id FROM t1 WHERE (v * 3 > 16) OR (v IS NOT NULL)
UPDATE t2 SET c = 'iibh' WHERE (NOT (n IS NOT NULL)) AND ((n = -10) OR (n IS NULL))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, -20, NULL)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, 9, 'z'), (3, NULL, 'e')
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'i'), (3, 0, -46, 'dy'), (4, 0, NULL, NULL)
INSERT INTO t3 (k) VALUES (6)
UPDATE t1 SET name = 'cu' WHERE ((name > name) OR (v * 2 <> 10)) AND (NOT ('ol' || name <= 'cxfiw'))
SELECT v + 4 FROM t1 WHERE v <= 48
INSERT INTO t3 (k, s) VALUES (25, 'goev'), (2, 'z')
INSERT INTO t1 (id, v, name) VALUES (17, -34, NULL), (11, -40, 'igcx')
SELECT c, c, c FROM t2
COMMIT
BEGIN
SELECT * FROM t1 WHERE (v > v) AND ((id + 8 > 15) OR (name <> name))
DELETE FROM t2 WHERE n - 4 <= -12
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, NULL, 'bfeao'), (4, 3, 4, 'abhv'), (3, 1, 49, NULL)
INSERT INTO t3 (k, s) VALUES (6, 'gizo'), (28, 'saa')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, 17, 'vy'), (2, 2, -15, 'vdhq')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT * FROM t1 WHERE v % -3 <> -19
COMMIT
BEGIN
SELECT * FROM t3 WHERE (NOT (k - 8 >= 31)) AND ((k > 7) OR ('rq' = 'lz'))
INSERT INTO t3 (k, s) VALUES (18, 'tre')
SELECT * FROM t2
INSERT INTO t3 (k, s) VALUES (17, 'la'), (6, 'x'), (10, 'l')
COMMIT
BEGIN
UPDATE t2 SET n = 19, c = c || 'oo' WHERE n IS NOT NULL
INSERT INTO t3 (k) VALUES (16), (19), (21)
SELECT id AS al0 FROM t1 WHERE (name > name) OR ('lx' || name <> 'ihnwl')
DELETE FROM t1 WHERE ((v < -34) OR (name <= name)) OR (name = name)
SELECT v, v FROM t1 WHERE (id + 5 <> 5) OR ((id <= 0) AND (name = name))
SELECT id, id FROM t1
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'gi')
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (38, -47, 'wol'), (13, -35, 'ldvk')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE NOT (v * 3 <= 13)
DELETE FROM t1 WHERE NOT (name = name)
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 28, 'njmep')
DELETE FROM t2 WHERE (n >= 8) AND ((a = 44) OR (b * 3 >= 27))
COMMIT
SELECT s FROM t3 WHERE k = 6
SELECT v AS al0, v + 5 FROM t1
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT * FROM t1 WHERE (v = -31) OR ((name <> name) AND (v >= -49))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -12, 'fpp'), (1, 2, 22, 'szaox')
DELETE FROM t3 WHERE s || 'llob' > 'ej'
INSERT INTO t1 (id, v, name) VALUES (28, -43, 'dhbt'), (21, 26, 'nsba')
INSERT INTO t3 (k, s) VALUES (18, 'uzuop'), (17, 't')
COMMIT
BEGIN
SELECT id / 3, id, name FROM t1 WHERE v <> 14
INSERT INTO t1 (id, v, name) VALUES (20, -41, 'soz')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, -30, NULL)
UPDATE t2 SET n = 32
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 9, 'd')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, NULL, 'buf')
INSERT INTO t1 (id, v, name) VALUES (0, -20, 'ek')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 0, 'ar')
SELECT a AS al0 FROM t2
COMMIT
INSERT INTO t1 (id, v, name) VALUES (15, -10, 'vjesw')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t2 SET c = c || 'mvab' WHERE b > -23
SELECT v, id % 3, v FROM t1
SELECT name, id + 4 FROM t1
UPDATE t1 SET v = v + 1, name = 'wfox' WHERE (id IS NULL) AND (NOT (name IS NOT NULL))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t2 SET c = c || 'p', n = n % 2
UPDATE t1 SET name = 'iad', v = 7
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (36, 11, 'emx'), (4, -48, 'afosi')
INSERT INTO t1 (id, v, name) VALUES (9, NULL, 'r'), (-4, 50, 'pku')
SELECT a / 7 FROM t2 WHERE c > 'lqqha'
ROLLBACK
BEGIN
DELETE FROM t3 WHERE ((s IS NOT NULL) OR (s || 'fxm' <> 'z')) OR ((k IS NOT NULL) AND (k < k))
INSERT INTO t3 (k, s) VALUES (27, 't')
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 38, 've')
INSERT INTO t1 (id, v, name) VALUES (5, -18, 'o'), (29, NULL, 'qoy')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT k, k, k + 9 AS al2 FROM t3 WHERE NOT ((s = s) AND (k = -9))
INSERT INTO t1 (id, v, name) VALUES (18, 13, 'vtav'), (21, -5, 'q'), (21, -23, NULL)
DELETE FROM t1 WHERE ((name IS NOT NULL) AND (id >= 2)) OR ((name >= 'owm') AND ('csf' || name <= 'ab'))
SELECT name FROM t1
DROP TABLE IF EXISTS t1
DELETE FROM t3
INSERT INTO t3 (k) VALUES (25), (28)
DELETE FROM t3
INSERT INTO t3 (k, s) VALUES (23, 'jhj'), (24, 'fz')
INSERT INTO t1 (id, v, name) VALUES (40, 9, 'f')
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -33, 'rxkwp')
COMMIT
BEGIN
SELECT v, name, id - 5 FROM t1
INSERT INTO t1 (id, v, name) VALUES (4, -18, 'zii'), (39, -33, 'ei'), (14, 2, 'otp')
DELETE FROM t2 WHERE (c <= c) OR ((c IS NULL) AND (c = c))
INSERT INTO t1 (id, v, name) VALUES (7, 48, NULL), (-3, 45, 'for'), (-5, NULL, 'veah')
UPDATE t3 SET s = s || 't' WHERE NOT ((s || 'ytfd' <> 'nfuvz') AND (k IS NOT NULL))
UPDATE t1 SET v = 7 WHERE name >= name
DELETE FROM t3
INSERT INTO t1 (id, v, name) VALUES (37, -9, 'p'), (-1, 28, 'tk')
UPDATE t3 SET s = 'zkgig' WHERE s = s
UPDATE t1 SET v = v % 7, name = name || 'oaix'
UPDATE t1 SET name = name || 'jmhcw', v = v + 4 WHERE id IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 37, 'rap')
COMMIT
BEGIN
SELECT c, c FROM t2 WHERE -41 <> 25
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -38, 'xcvj')
DELETE FROM t3 WHERE k % 2 < 43
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -7, 'ust')
DELETE FROM t1 WHERE (NOT (id IS NULL)) OR (NOT (v <= id))
INSERT INTO t2 (a, b, n, c) VALUES (6, 1, -26, 'gqms')
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, 28, NULL)
SELECT name, id, id % 7 AS al2 FROM t1 WHERE ('kd' || name >= 'pxp') AND ('usp' || name >= 'lxdiu')
SELECT s, s, k FROM t3
UPDATE t1 SET name = name || 'rlhrn', v = -9
COMMIT
SELECT k, s FROM t3 WHERE ((s IS NULL) AND (k <= -49)) AND ((s <> s) AND (k = -35))
BEGIN
SELECT name, v, id FROM t1 WHERE ((id <> -45) OR (name >= name)) AND ((v + 8 <> -2) AND (id % -3 > 42))
DELETE FROM t3
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (5, 13, 'qwypf')
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -1, 'g')
INSERT INTO t1 (id, v, name) VALUES (15, -21, NULL), (15, NULL, NULL), (18, -24, 'b')
SELECT k FROM t3 WHERE NOT (NOT (k + 2 = 11))
INSERT INTO t1 (id, v, name) VALUES (39, NULL, 'yuxcf'), (31, -36, 'jywqj')
SELECT k + 1 AS al0, k FROM t3 WHERE NOT ((k - 1 <= -32) AND (s IS NULL))
SELECT id - 2, v, v / -3 AS al2 FROM t1
INSERT INTO t1 (id, v, name) VALUES (3, -10, 'lhre')
INSERT INTO t1 (id, v, name) VALUES (14, NULL, NULL), (35, 38, 's')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3
SELECT n, n FROM t2 WHERE b = n
ROLLBACK
BEGIN
SELECT * FROM t2
SELECT id + 9 FROM t1
COMMIT
BEGIN
SELECT k FROM t3 WHERE k * 2 > 29
UPDATE t2 SET n = n % -3, c = c || 'gnzp'
INSERT INTO t3 (k) VALUES (18), (2)
SELECT k AS al0 FROM t3
UPDATE t1 SET v = v % 3, name = name || 'gl' WHERE ((30 < -28) AND (v + 6 > 33)) OR (40 < 43)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t2 WHERE c || 'hxvv' >= 'xma'
INSERT INTO t1 (id, v, name) VALUES (36, -16, 'ikzlo'), (27, -44, 'bnfv')
COMMIT
UPDATE t2 SET n = n - 1, c = 'yxz'
INSERT INTO t3 (k, s) VALUES (3, NULL), (20, 'hb')
BEGIN
UPDATE t2 SET c = c || 'kvrn' WHERE NOT ((c > c) OR (c IS NOT NULL))
INSERT INTO t3 (k, s) VALUES (22, 'zkfcc')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -44, 'l'), (0, 2, NULL, 'czfpe')
COMMIT
BEGIN
SELECT * FROM t3 WHERE NOT (s <> s)
SELECT k % 3 AS al0, s FROM t3
UPDATE t1 SET name = name || 'frb', v = v + 6 WHERE ((v * 3 > -12) AND ('oy' || name >= 'qp')) OR ((name = name) AND (id = 29))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (11, 'za')
SELECT * FROM t1
SELECT k / 2 AS al0, k + 2 FROM t3 WHERE k + 5 <> -24
SELECT * FROM t1
UPDATE t1 SET v = 46, name = 'jqwhl' WHERE ((name = name) AND (v <= v)) AND ((name IS NULL) AND (name IS NOT NULL))
COMMIT
SELECT * FROM t2 WHERE NOT ((n + 1 = -4) AND (n <= 46))
INSERT INTO t3 (k, s) VALUES (15, 'ky'), (17, NULL)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (20, 0, 'j'), (13, -10, 'r'), (10, NULL, 'trbny')
UPDATE t2 SET c = 'o', n = n % 7
UPDATE t3 SET s = 'yjwr' WHERE ((s >= 'ydb') OR ('fxx' || s >= 'rta')) AND (s < 'yuw')
UPDATE t3 SET s = s || 'szuqx'
DELETE FROM t3 WHERE k = k
SELECT * FROM t1 WHERE name < 'umyz'
INSERT INTO t1 (id, v, name) VALUES (11, 36, 'wfbt'), (23, NULL, 'entbh'), (30, -34, 'dnxd')
SELECT v % 7, id FROM t1 WHERE ((id * 3 = -42) AND (v + 9 = -36)) AND (NOT (name IS NULL))
DELETE FROM t2 WHERE c = 'q'
UPDATE t1 SET v = v + 9 WHERE (NOT (-41 > 22)) OR (name IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (34, NULL, 'xi'), (17, 14, 'oyqjs'), (-5, -14, 'h')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE id % 2 = 46
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
DELETE FROM t3 WHERE k * 2 >= 35
SELECT name FROM t1 WHERE v = 37
UPDATE t2 SET c = c || 'toqy' WHERE 'h' || c < 'a'
INSERT INTO t3 (k, s) VALUES (7, 'f')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -26, NULL), (5, 3, 49, 'bl')
SELECT * FROM t3 WHERE s || 'ktz' < 'wshsg'
INSERT INTO t1 (id, v, name) VALUES (1, -49, NULL), (20, 39, 'irf'), (22, 9, 'cdz')
COMMIT
BEGIN
SELECT n, n - 9 AS al1 FROM t2 WHERE ((n < 39) OR (n > a)) AND (NOT (c > c))
SELECT id, v FROM t1 WHERE NOT (id >= v)
UPDATE t2 SET c = c || 'vue', n = 23
UPDATE t1 SET v = v + 4 WHERE v > -22
SELECT * FROM t1 WHERE (id > -38) OR (('zr' < 'nf') AND (v >= v))
SELECT k FROM t3
DELETE FROM t2 WHERE ((c >= c) OR (c = c)) AND (NOT (c = c))
SELECT name, name, id FROM t1 WHERE id % 7 <> -4
INSERT INTO t3 (k, s) VALUES (9, 'vm')
COMMIT
BEGIN
SELECT k AS al0 FROM t3 WHERE k - 8 > -2
SELECT * FROM t2 WHERE (('b' >= 'hxao') OR (c >= c)) AND (n >= a)
DELETE FROM t3 WHERE s > s
DROP TABLE t2
INSERT INTO t1 (id, v, name) VALUES (11, 24, 'vpt'), (36, 5, 'ujnnu'), (14, -26, 'ucx')
UPDATE t1 SET name = 'ywhk'
ROLLBACK
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 0, 'jescr')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, NULL, 'j')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE (NOT (s = s)) OR (NOT (k - 9 <> 13))
UPDATE t2 SET n = n % 2, c = c || 'pj' WHERE (n <= -9) AND ((b * 3 <> -39) OR (c <= c))
INSERT INTO t2 (a, b, n, c) VALUES (1, 3, -13, 'vt'), (4, 2, NULL, NULL), (2, 1, 8, 'mdqpf')
SELECT b - 3 AS al0, c FROM t2 WHERE NOT (a + 2 <= -28)
INSERT INTO t1 (id, v, name) VALUES (11, -1, 'qca'), (30, -35, 'qrct'), (33, 10, 'fufn')
SELECT * FROM t2 WHERE c <> c
DROP TABLE IF EXISTS t1
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 26, 'cbv')
BEGIN
INSERT INTO t3 (k, s) VALUES (29, 'tv')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -16, NULL)
DELETE FROM t1
UPDATE t3 SET s = 'kclnw' WHERE NOT (s <= 'a')
UPDATE t1 SET name = NULL, v = v % 7 WHERE (NOT (id <= id)) AND (NOT (id <= -19))
INSERT INTO t1 (id, v, name) VALUES (23, -48, 'pq'), (33, 32, 'iex'), (11, 24, 'ujy')
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
SELECT a, b AS al1 FROM t2
SELECT v, name FROM t1
DELETE FROM t1 WHERE ((id + 8 < -27) AND (name IS NOT NULL)) AND ((id <= v) AND (name = name))
SELECT * FROM t2 WHERE ((c >= 'wjnpy') OR (c IS NOT NULL)) OR (n * 2 > -37)
INSERT INTO t1 (id, v, name) VALUES (29, NULL, 'bb'), (9, NULL, NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k, k, k FROM t3
SELECT s FROM t3 WHERE s IS NOT NULL
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = 'cxb' WHERE s IS NULL
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -27, 'ackl')
INSERT INTO t1 (id, v, name) VALUES (33, -41, 'mzyby'), (35, 20, 'hqky')
SELECT n AS al0 FROM t2 WHERE (a + 3 < 7) OR ('yzq' = 'uuwac')
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 50, 'jskx'), (4, 1, -49, NULL)
SELECT n, a, 32 AS al2 FROM t2 WHERE (NOT (c >= 'fb')) OR (NOT (b = 26))
UPDATE t2 SET c = c || 'gsl', n = n - 3
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, 50, 'k'), (1, 3, 5, 'r')
DELETE FROM t2 WHERE ((a - 6 <> -49) AND (c IS NULL)) OR (-42 > -39)
DROP TABLE IF EXISTS t2
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
BEGIN
SELECT id FROM t1 WHERE v IS NOT NULL
INSERT INTO t3 (k, s) VALUES (30, 'ucpib')
UPDATE t2 SET n = n % 7
UPDATE t3 SET s = 'ipbw' WHERE ((k - 6 < -42) AND (s <= 'cegc')) OR (s < s)
DELETE FROM t2
SELECT * FROM t1 WHERE id <= id
UPDATE t2 SET c = 'p' WHERE NOT ('nu' || c >= 'zrah')
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (13, NULL)
UPDATE t2 SET c = c || 'u', n = n - 9
INSERT INTO t1 (id, v, name) VALUES (10, 10, 'hhz'), (4, 47, 'r')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (1, 4, 'v'), (0, 8, NULL), (17, 48, 'autho')
INSERT INTO t3 (k, s) VALUES (18, 'utv'), (20, 'u')
UPDATE t2 SET n = n - 8, c = 'mrwf'
SELECT a AS al0, 4 AS al1 FROM t2 WHERE c >= c
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, 18, 'mrr'), (5, 1, -35, 'wgms')
UPDATE t2 SET n = n % 3, c = c || 'p' WHERE ('pzui' > 'tjv') AND (c <> c)
COMMIT
BEGIN
SELECT v % 2 AS al0, name, id - 3 FROM t1
INSERT INTO t1 (id, v, name) VALUES (32, 31, 'tljvi'), (32, -45, 'fibr'), (34, -28, NULL)
SELECT v AS al0 FROM t1 WHERE NOT (v < v)
SELECT 26 AS al0 FROM t2
SELECT name, v % 2 AS al1, v AS al2 FROM t1 WHERE ('riiv' <= 'ijed') AND (name IS NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 20, 'wlajx')
SELECT id AS al0, name, id AS al2 FROM t1 WHERE NOT (NOT (-14 = 39))
INSERT INTO t1 (id, v, name) VALUES (11, -48, 'fc')
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 41, 'cj')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t2 WHERE n < 21
UPDATE t1 SET v = v % -3 WHERE ((id + 7 < -49) OR (v IS NULL)) AND (id >= -10)
INSERT INTO t1 (id, v, name) VALUES (1, 5, 'n'), (4, 41, 'nnyh')
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -8, 'vhrd')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT id, v - 1 FROM t1 WHERE (name <> name) OR (name > name)
SELECT s, k FROM t3 WHERE k <> k
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (21, 'ssv'), (0, 'qdx')
SELECT n % -3 AS al0, c FROM t2 WHERE -20 >= -45
INSERT INTO t3 (k, s) VALUES (2, 'sn'), (24, 'jgqgg'), (3, 'fd')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b FROM t2 WHERE 'ga' = 'r'
SELECT * FROM t1 WHERE ((id % 7 > -24) OR ('gty' || name <> 'noyl')) OR (id > v)
SELECT n + 5 AS al0, -36, b - 8 FROM t2 WHERE 'lsm' > 'xe'
SELECT name, name FROM t1 WHERE id > 33
UPDATE t1 SET v = 50 WHERE (name <= name) AND (v + 4 <= 16)
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, -47, 'ij'), (5, 2, NULL, 'qj')
SELECT v + 1, id, v FROM t1
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t3 (k) VALUES (29)
UPDATE t1 SET name = 'lc', v = v % 7
DELETE FROM t1
SELECT * FROM t1 WHERE (v % 7 <= -27) OR ((id IS NULL) AND (-28 <> -17))
SELECT k % -3 AS al0, k, k AS al2 FROM t3 WHERE ((k + 7 > -7) OR ('e' < 'drxl')) OR (s <> s)
INSERT INTO t1 (id, v, name) VALUES (24, 24, 'lung'), (20, -33, 'awfms'), (11, 14, 'gic')
SELECT k, k, s FROM t3 WHERE (s = 'jef') AND (k = 26)
SELECT v FROM t1 WHERE v >= 32
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 39, 'knmwk')
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 'qmhrr'), (11, 'x'), (14, 'd')
UPDATE t3 SET s = 'cts' WHERE (k = 27) AND (s = 'ddnt')
SELECT k % -3 AS al0, k - 6 AS al1, k FROM t3 WHERE k % 3 > 24
SELECT n - 6 AS al0, c FROM t2
SELECT b FROM t2
SELECT name FROM t1
SELECT 45 AS al0, v, v FROM t1
COMMIT
UPDATE t1 SET name = name || 'exxw', v = v % 3 WHERE id + 3 <> 13
SELECT n FROM t2 WHERE (b IS NULL) AND (a = b)
BEGIN
INSERT INTO t1 (id, v, name) VALUES (14, -46, 'go'), (27, 10, 'tzq'), (29, -42, 'rwbbh')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE ((s || 'ykznu' <= 'k') AND (-46 >= -45)) OR ('fv' || s = 'wbm')
INSERT INTO t1 (id, v, name) VALUES (23, 17, 'orf')
ROLLBACK
BEGIN
DELETE FROM t2 WHERE 38 > 16
SELECT k + 7 FROM t3 WHERE NOT ((k - 3 <> -20) AND (s <= s))
UPDATE t3 SET s = 'db'
SELECT v, id - 7, id FROM t1 WHERE ((id * 3 <= -45) OR (id > id)) AND ((id - 1 = -30) OR (id > v))
INSERT INTO t1 (id, v, name) VALUES (40, NULL, 'eceb'), (18, -43, NULL), (30, 17, 'jj')
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (0, 'tljno'), (28, 'gc')
DROP TABLE IF EXISTS t1
COMMIT
BEGIN
DELETE FROM t3
SELECT * FROM t3
UPDATE t3 SET s = 'aduma' WHERE s <> s
INSERT INTO t3 (k, s) VALUES (27, 'dymdg'), (29, 'ccpfz')
SELECT * FROM t1 WHERE name || 'dojz' >= 'hlv'
DELETE FROM t3 WHERE ((s || 'scs' < 'nnff') OR (k IS NOT NULL)) AND (k = -29)
DELETE FROM t2 WHERE n IS NOT NULL
INSERT INTO t3 (k, s) VALUES (20, 'ftq'), (9, 'khpw')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (40, -11, 'lp'), (4, 5, 'cu'), (20, 18, 'xdvk')
SELECT k, k FROM t3 WHERE (k <= k) OR (k % 3 < -36)
INSERT INTO t3 (k) VALUES (0), (29)
SELECT b AS al0, n, -24 FROM t2 WHERE NOT ((a + 4 <= 15) AND (n > 49))
SELECT n FROM t2 WHERE (n <> -21) AND (NOT (a * 2 < -15))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t2 SET n = n % -3, c = 'm' WHERE NOT ((c > c) AND (n % 2 >= -3))
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT c, a + 7 AS al1 FROM t2 WHERE ((a % 7 > 32) OR (b = b)) AND ((n % 7 >= -1) OR (b <= a))
UPDATE t2 SET c = c || 'rr' WHERE NOT (NOT (b <> a))
UPDATE t2 SET c = 'ehyx', n = n % 7 WHERE ((c || 'tkaws' < 'tgs') OR (b + 1 >= 9)) AND (b > n)
INSERT INTO t3 (k, s) VALUES (18, 'ckq'), (16, 'j'), (10, 'f')
SELECT name FROM t1
UPDATE t1 SET v = v - 2 WHERE (name >= name) OR (id % 2 <= -35)
UPDATE t3 SET s = 'eb' WHERE ((k < k) AND (k + 1 >= -42)) AND (s <> 't')
SELECT s FROM t3 WHERE NOT (NOT (k < 10))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
COMMIT
INSERT INTO t3 (k, s) VALUES (28, 'ds')
BEGIN
UPDATE t3 SET s = s || 'e' WHERE ((k IS NOT NULL) OR (s > 'dv')) OR ((s IS NOT NULL) OR (44 > 45))
SELECT * FROM t1
SELECT -43 AS al0 FROM t3 WHERE (k IS NOT NULL) OR (k % 7 >= 26)
UPDATE t3 SET s = s || 'zbrif' WHERE s <> s
SELECT * FROM t3 WHERE (s < s) OR (NOT ('b' <> 'hpp'))
INSERT INTO t1 (id, v, name) VALUES (13, 37, 'ycwl'), (40, -41, 'fxhn')
INSERT INTO t3 (k) VALUES (23), (22)
COMMIT
SELECT name, name FROM t1 WHERE v <> v
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-5, -25, 'y'), (6, NULL, 'numar'), (0, 32, 'wp')
SELECT k AS al0, k AS al1, k FROM t3 WHERE (k % 2 > -7) OR ((s <= s) AND (k + 9 > 11))
SELECT a FROM t2
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -31, 'rxyg')
INSERT INTO t3 (k) VALUES (22)
COMMIT
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (10, 'g'), (23, 'euhm'), (22, 'dhry')
INSERT INTO t1 (id, v, name) VALUES (8, -2, 'tuqsz')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 6, 'xyb'), (0, 2, 19, 'qbcl')
UPDATE t1 SET name = name || 'h', v = 42
UPDATE t3 SET s = 'vuzn' WHERE (s < 'lqelw') OR (k + 9 >= -27)
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, 4, 'ukl')
UPDATE t1 SET name = name || 'vcxx', v = v - 5 WHERE v >= v
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 0, 'kw'), (2, 4, -45, 'msbbs'), (1, 3, 31, NULL)
SELECT b, n AS al1 FROM t2 WHERE b + 5 <> -16
COMMIT
SELECT 5 AS al0, id FROM t1 WHERE NOT (name <= 'qp')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v + 4
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = c || 'oiftg' WHERE (NOT (b <> b)) AND (b + 8 = 24)
SELECT * FROM t3
INSERT INTO t1 (id, v, name) VALUES (22, 17, 'yfdh'), (16, -7, 'qa')
INSERT INTO t3 (k, s) VALUES (25, 'k')
UPDATE t1 SET name = 'opisq'
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (3, 43, 'alo'), (6, 29, 'kv')
COMMIT
SELECT v FROM t1 WHERE NOT ((id = -46) AND (45 >= -5))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (27, 'hny')
UPDATE t2 SET c = 'sq'
SELECT n, n AS al1 FROM t2 WHERE n + 5 <> -2
DELETE FROM t3 WHERE k > -18
INSERT INTO t1 (id, v, name) VALUES (37, 31, NULL), (31, -37, NULL)
SELECT b AS al0, n + 4 AS al1, n + 3 FROM t2 WHERE NOT (NOT (n - 9 <= 1))
SELECT k AS al0, k FROM t3
UPDATE t2 SET n = n % -3 WHERE c < c
UPDATE t3 SET s = s || 'bw'
SELECT v FROM t1 WHERE NOT (name >= name)
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (4)
UPDATE t1 SET v = v % 2
SELECT * FROM t1 WHERE id >= 47
UPDATE t2 SET c = 'pxy' WHERE (a + 5 = -39) AND ((n IS NOT NULL) OR (b <> 45))
SELECT * FROM t2 WHERE ((b = 44) AND (a < a)) AND (b IS NOT NULL)
ROLLBACK
DROP TABLE IF EXISTS t3
BEGIN
INSERT INTO t1 (id, v, name) VALUES (26, -44, 'lp'), (20, 40, 'voiw'), (16, 43, 'n')
SELECT k, k FROM t3 WHERE k <> -7
SELECT v / -3, id, -43 FROM t1 WHERE id > -8
SELECT id % 2, id, name FROM t1 WHERE v <= id
COMMIT
INSERT INTO t3 (k, s) VALUES (6, 'p'), (24, 'vtrl'), (9, 'jg')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (34, 4, 'iglhh'), (25, 32, 'gnxom'), (24, NULL, 'fgylr')
SELECT k AS al0 FROM t3
SELECT * FROM t2 WHERE n IS NULL
SELECT * FROM t2 WHERE (NOT (c <> c)) OR (('fg' || c = 'yive') AND (a > n))
UPDATE t1 SET name = name || 'tay' WHERE ((id + 5 < -38) AND (v >= id)) OR ('m' || name = 'ogm')
DELETE FROM t2
DELETE FROM t1 WHERE ((id % 7 <> 43) AND (name || 'lpq' <> 'kh')) AND ((name || 'w' < 'mqovr') OR (name >= 'fu'))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, -32, 'etwsp')
INSERT INTO t3 (k, s) VALUES (25, 'gb'), (23, 'ne'), (30, 'smp')
UPDATE t2 SET n = n + 6, c = c || 'cyye' WHERE b IS NULL
SELECT name FROM t1 WHERE ((name <= name) AND (id - 4 <= 38)) AND (NOT (id % -3 >= -9))
SELECT s, k, k - 1 AS al2 FROM t3 WHERE ((s IS NULL) AND (k IS NOT NULL)) AND ((k <> k) AND (k + 8 <= 49))
COMMIT
INSERT INTO t3 (k, s) VALUES (0, 'd'), (25, 'qqc')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t2
SELECT c FROM t2 WHERE (NOT (b - 6 <> -32)) OR (NOT (b <= b))
UPDATE t3 SET s = 'r' WHERE (NOT (k * 2 < -45)) OR (k < -16)
SELECT v - 8 AS al0, name, v AS al2 FROM t1 WHERE (NOT (name <= 'xbia')) AND (v > 32)
SELECT k, k % 3 AS al1 FROM t3
COMMIT
BEGIN
DELETE FROM t1 WHERE NOT ((v IS NOT NULL) AND (name IS NOT NULL))
SELECT a AS al0 FROM t2 WHERE (NOT (a + 4 = 37)) OR ((b % -3 > -5) OR (b IS NULL))
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, 47, 'kjw'), (0, 3, -22, 'kltc')
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'njly' WHERE s >= s
UPDATE t1 SET name = name || 'lbew', v = v % -3 WHERE (v - 2 = -20) AND ((name > name) OR (v % 2 < -12))
UPDATE t3 SET s = s || 'ejjwl' WHERE (k <= k) AND (k >= k)
SELECT b / -3 AS al0 FROM t2 WHERE ((n <> b) OR (b + 3 = -50)) AND ((c || 'pukpa' < 'l') OR (n = n))
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, -3, 'bpc'), (1, 3, 9, 'vx'), (2, 1, 29, 'dl')
COMMIT
BEGIN
DELETE FROM t1 WHERE id + 8 <> -47
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, 0, 'zr'), (4, 4, 12, NULL), (3, 4, 33, 'xzjug')
UPDATE t3 SET s = s || 'vxcjx' WHERE NOT (s > s)
SELECT k AS al0 FROM t3 WHERE 'lrij' = 'nm'
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'hzqdk' WHERE ((k >= k) AND (k * 2 = 19)) OR ((s IS NULL) OR (k = k))
SELECT * FROM t1 WHERE (id <= 31) AND ((v IS NOT NULL) OR (name <> name))
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (0, 'blgk'), (28, 'keoh'), (7, 'ui')
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -14, 'hunnu')
SELECT a AS al0, a, n FROM t2
UPDATE t2 SET n = n % 7, c = 'jm' WHERE a - 2 < 24
COMMIT
UPDATE t3 SET s = 'jh' WHERE k + 7 >= 38
BEGIN
SELECT * FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (8)
DROP TABLE IF EXISTS t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'mimvz' WHERE NOT (k <= -42)
UPDATE t1 SET name = 'f', v = v % 7 WHERE (NOT (name IS NOT NULL)) AND ('ik' || name = 'he')
UPDATE t1 SET name = 'ycf', v = v + 7 WHERE name IS NOT NULL
SELECT id / 3 AS al0, id FROM t1 WHERE ((name IS NOT NULL) OR (v <= -40)) AND ((name = 'wlerp') AND (v + 3 = -19))
INSERT INTO t1 (id, v, name) VALUES (37, 25, 'asst'), (27, NULL, NULL)
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (5, -11, 'amyb'), (15, -31, 'islb'), (9, 36, 'rqpi')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t2 SET n = -47 WHERE c IS NULL
SELECT k, k FROM t3
INSERT INTO t3 (k, s) VALUES (2, 'hui'), (3, 'p'), (7, 'kqzdb')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -16, 'eovo'), (5, 2, 12, 'vstil'), (5, 6, 49, 'k')
INSERT INTO t3 (k) VALUES (12), (28), (11)
INSERT INTO t1 (id, v, name) VALUES (-4, 32, NULL), (-1, 5, 'd')
INSERT INTO t3 (k) VALUES (8), (11), (27)
INSERT INTO t1 (id, v, name) VALUES (17, NULL, 'k')
UPDATE t1 SET v = v - 4, name = name || 'unsk'
DELETE FROM t3
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -29, 'hdrxc'), (0, 4, 42, NULL), (2, 2, -10, 'gy')
UPDATE t1 SET v = v % 7
SELECT name, id + 4 AS al1 FROM t1 WHERE ((name IS NOT NULL) AND (id IS NOT NULL)) AND (id % -3 < 24)
UPDATE t3 SET s = s || 'qg'
INSERT INTO t1 (id, v, name) VALUES (40, 19, 'dg'), (25, 32, 'fwat'), (24, 40, 'hb')
INSERT INTO t1 (id, v, name) VALUES (3, 13, NULL), (4, -10, 'l'), (16, NULL, NULL)
ROLLBACK
BEGIN
DELETE FROM t2 WHERE a > 24
UPDATE t1 SET v = v % 3 WHERE id IS NULL
DELETE FROM t1 WHERE ((name || 't' < 'otq') AND (id <= v)) OR (name <= name)
SELECT k FROM t3
SELECT id % 7 AS al0, id, name FROM t1
INSERT INTO t3 (k) VALUES (29)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -28, 'tcx'), (0, 5, -3, 'yj')
SELECT n % 3, c, a / 7 FROM t2 WHERE NOT (('jajl' || c <= 'a') OR (b IS NULL))
SELECT a FROM t2 WHERE ((-5 > 0) AND (a IS NULL)) AND ((n - 1 > -24) AND (20 >= 38))
UPDATE t2 SET n = n % -3 WHERE a = b
COMMIT
BEGIN
UPDATE t2 SET n = n - 1, c = c || 'o' WHERE NOT (NOT (a <= a))
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (2), (19)
INSERT INTO t1 (id, v, name) VALUES (23, 45, 'os')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, 49, 'tu'), (3, 3, -44, NULL), (1, 6, -12, NULL)
INSERT INTO t1 (id, v, name) VALUES (27, NULL, 'qh')
DELETE FROM t3 WHERE k <> 16
UPDATE t1 SET name = 'qvs'
SELECT * FROM t2 WHERE c IS NOT NULL
SELECT k AS al0, s, k FROM t3 WHERE (('f' || s < 'lgyg') OR (k = 0)) OR (NOT (k > k))
DELETE FROM t1 WHERE ((name IS NOT NULL) OR (v IS NULL)) OR (v > v)
SELECT 42, v FROM t1 WHERE (NOT (v IS NULL)) OR (name > name)
DROP TABLE IF EXISTS t2
UPDATE t2 SET n = n + 3, c = c || 'e' WHERE c < c
ROLLBACK
SELECT v + 4 AS al0, id, v / 2 AS al2 FROM t1 WHERE v <> v
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t3 (k) VALUES (16), (16)
DELETE FROM t1 WHERE v = v
INSERT INTO t1 (id, v, name) VALUES (28, 40, 'cfyr'), (35, -49, 'yvuu'), (14, NULL, 'ldk')
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, NULL, 'afl'), (4, 0, -22, 'bu')
SELECT * FROM t1 WHERE name = name
SELECT * FROM t3 WHERE s IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (-4, NULL, 'nbn')
SELECT * FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t3 WHERE (NOT (s || 'yw' > 'owic')) OR ('spne' || s > 'xyku')
DELETE FROM t1 WHERE id <= 35
UPDATE t3 SET s = 'gcbmo' WHERE k IS NOT NULL
COMMIT
UPDATE t2 SET c = NULL WHERE n <= -11
BEGIN
DELETE FROM t2 WHERE (a = -32) OR (49 >= 45)
INSERT INTO t1 (id, v, name) VALUES (14, NULL, NULL), (32, -38, NULL)
INSERT INTO t3 (k) VALUES (13), (10)
INSERT INTO t1 (id, v, name) VALUES (11, NULL, 'aq')
SELECT c FROM t2
DROP TABLE t2
SELECT k, k / 2, k / -3 FROM t3
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t1 SET name = NULL, v = 22 WHERE name <= 'wyshg'
UPDATE t3 SET s = 'hef'
UPDATE t3 SET s = s || 'i' WHERE s < 'h'
ROLLBACK
BEGIN
DELETE FROM t3
UPDATE t1 SET v = 21, name = name || 'rb' WHERE NOT ((v = -36) OR (id % 2 <> -50))
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -38, 'gz'), (4, 0, 35, 'm'), (4, 5, NULL, 'yid')
SELECT name, id / 3 AS al1 FROM t1 WHERE (('q' > 'j') AND (name <> 'tvo')) AND ((v >= v) OR (v = -24))
SELECT * FROM t2 WHERE 'lhu' || c <> 'mj'
INSERT INTO t1 (id, v, name) VALUES (26, -3, NULL)
SELECT a, a AS al1, c FROM t2
SELECT id % -3 AS al0, v AS al1, v FROM t1 WHERE name <= name
SELECT k + 6 AS al0, k FROM t3 WHERE k IS NOT NULL
INSERT INTO t3 (k, s) VALUES (27, 'zb'), (17, 'z'), (21, 'g')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t2 WHERE (NOT (a >= n)) OR (('c' = 'dgm') AND (a IS NULL))
UPDATE t1 SET v = v % 7, name = name || 'elxg' WHERE ((name IS NOT NULL) AND (name > name)) AND (v = id)
UPDATE t2 SET c = 'q'
INSERT INTO t3 (k, s) VALUES (1, 'oipy'), (20, 'ow'), (11, 'egq')
INSERT INTO t3 (k) VALUES (3)
UPDATE t2 SET n = -44, c = c || 'wzjm' WHERE NOT (('tc' || c <> 'xxk') OR (c = 'vfar'))
UPDATE t3 SET s = 'juj'
UPDATE t1 SET v = v - 7 WHERE (name <= name) AND (name >= name)
UPDATE t2 SET c = c || 'ugje'
DELETE FROM t3 WHERE (k + 6 >= 2) OR ((k > k) OR (s = 'bxmxy'))
COMMIT
BEGIN
SELECT * FROM t2 WHERE (c > c) OR (NOT (n >= a))
UPDATE t3 SET s = s || 'aw' WHERE 'oq' || s >= 'j'
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'ft')
INSERT INTO t1 (id, v, name) VALUES (-1, -12, 'kaucr')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 17, 'hwkcw'), (3, 3, -13, 'ggx')
SELECT * FROM t2 WHERE (a * 3 < 46) OR ((-9 > 36) OR (c = c))
DELETE FROM t2 WHERE c > 'xbxq'
SELECT * FROM t3 WHERE NOT (NOT (s = s))
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, NULL, 'xy'), (6, 4, -27, NULL)
SELECT id, v FROM t1
DELETE FROM t3 WHERE ((k IS NULL) AND (s >= s)) OR (NOT (k > k))
INSERT INTO t3 (k, s) VALUES (21, 'zdj'), (21, 'dy')
SELECT 19, k, s FROM t3 WHERE (k + 2 <> -11) OR ((s IS NOT NULL) OR (s || 'hy' = 'p'))
SELECT b - 1 AS al0, b - 5 AS al1 FROM t2 WHERE c IS NOT NULL
SELECT c, a FROM t2
SELECT id, v FROM t1 WHERE NOT (name >= name)
SELECT * FROM t2 WHERE -40 >= 30
SELECT k + 2, k FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, 18, 'a'), (6, 1, 8, NULL), (2, 3, -21, 'gos')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, a AS al1 FROM t2 WHERE c < c
DELETE FROM t2
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, 25, 'cj'), (4, 2, NULL, 'nmck'), (3, 4, -27, 'us')
SELECT name, id / 7 FROM t1
BEGIN
UPDATE t1 SET name = NULL, v = v + 1 WHERE (id - 3 < -50) OR (name = 'wj')
SELECT s, s, k + 5 AS al2 FROM t3 WHERE (NOT (k < k)) AND ((k + 8 = 35) AND (s IS NOT NULL))
UPDATE t3 SET s = 'rfi'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (19, 8, 'lorbk'), (-5, NULL, 'sse')
DELETE FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, NULL, 'w')
SELECT * FROM t2
SELECT a, c FROM t2 WHERE c IS NULL
INSERT INTO t3 (k, s) VALUES (1, 'fpw'), (15, 'zhxn')
COMMIT
BEGIN
SELECT n - 6, a FROM t2 WHERE (('ezcdu' || c >= 'ih') OR (c <= 'qsp')) OR ((c = 'gvhze') OR (c <= c))
INSERT INTO t3 (k) VALUES (18), (9)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, -33, 'o')
UPDATE t3 SET s = s || 'wgqmi' WHERE NOT ((s IS NULL) OR (k < -6))
SELECT * FROM t2
SELECT b % -3 AS al0, b AS al1, a / -3 FROM t2 WHERE a <> b
DELETE FROM t2 WHERE NOT (NOT (-40 = -14))
SELECT * FROM t2 WHERE c = c
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (15, 28, 'giwx'), (16, -49, 'kwpou')
UPDATE t2 SET c = 'pqlm', n = n - 4 WHERE b IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (5, 0, -28, 'ybzrg')
INSERT INTO t1 (id, v, name) VALUES (-2, NULL, 'a')
INSERT INTO t3 (k, s) VALUES (17, 'cbwo'), (18, 'iaiyd')
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -9, 'ohnng'), (5, 2, -13, 'kns')
DELETE FROM t2 WHERE ((48 < 43) AND (n > 4)) OR ((a - 8 < 18) OR (n * 2 > -45))
UPDATE t3 SET s = 'ufc'
INSERT INTO t1 (id, v, name) VALUES (18, 10, 't'), (-3, -43, 'kk'), (11, 40, NULL)
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (29, 15, 'xc'), (8, -27, NULL), (9, NULL, 'lcml')
DELETE FROM t2 WHERE a <> -15
UPDATE t1 SET v = v + 5, name = name || 'b' WHERE name <> name
INSERT INTO t3 (k, s) VALUES (16, 'fgi')
SELECT k AS al0, s FROM t3 WHERE k < k
SELECT * FROM t1 WHERE v + 3 >= -50
DELETE FROM t3 WHERE ((s IS NULL) AND (s IS NOT NULL)) OR ((s <= s) AND ('aupdu' || s > 'gqsuk'))
UPDATE t1 SET v = v % 3, name = 'st' WHERE ((name > name) OR (name IS NULL)) OR (NOT (id = -31))
SELECT n, b AS al1 FROM t2 WHERE a > b
UPDATE t1 SET v = 13, name = name || 'tvwi' WHERE name = name
COMMIT
UPDATE t1 SET name = 'hvho', v = 11 WHERE v = -7
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -15, 'jzqdx'), (6, 2, 8, 'wtg')
SELECT v % 7, name, name FROM t1 WHERE NOT ('cyytt' <> 'errwm')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3 WHERE s >= s
SELECT * FROM t2 WHERE n <> 39
DROP TABLE IF EXISTS t2
UPDATE t3 SET s = s || 'asnkt'
SELECT k + 6 AS al0, k FROM t3 WHERE k < k
COMMIT
UPDATE t2 SET c = c || 'kan'
INSERT INTO t3 (k, s) VALUES (15, 'puml'), (3, 'szr')
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, 0, 'jcltv'), (0, 5, -5, 'jbe')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'eymwd'
UPDATE t2 SET c = c || 'h' WHERE b = -26
UPDATE t2 SET n = 27
UPDATE t3 SET s = s || 's' WHERE s >= s
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'bggpv')
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT c FROM t2 WHERE (a % 2 >= -32) AND (n <= 21)
INSERT INTO t3 (k, s) VALUES (30, 'hap')
DELETE FROM t1 WHERE v % 2 >= 1
SELECT c, b FROM t2 WHERE 43 <> 49
SELECT * FROM t3 WHERE k IS NOT NULL
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (11, -2, 'aov')
SELECT s FROM t3 WHERE (k * 3 <= -48) OR ((k = k) OR ('xgdz' || s >= 'wvn'))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT id FROM t1 WHERE (id <> id) AND (NOT (id < 4))
COMMIT
DELETE FROM t1
BEGIN
SELECT k FROM t3 WHERE 35 <= 25
SELECT 16, k FROM t3 WHERE k + 4 > -44
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, -25, 'pj'), (3, 3, 9, 't')
SELECT id - 4 AS al0, name, id % 2 FROM t1 WHERE v IS NOT NULL
SELECT * FROM t2 WHERE (a >= -5) OR (c IS NULL)
SELECT a - 3, -38 AS al1, a + 4 AS al2 FROM t2 WHERE (NOT (b < b)) AND (a IS NOT NULL)
SELECT -17 AS al0 FROM t3 WHERE (s <= s) OR (NOT (k + 4 < -34))
DELETE FROM t2
UPDATE t1 SET v = v - 5 WHERE (v % 2 > 10) AND (v < -13)
COMMIT
DELETE FROM t3
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DROP TABLE IF EXISTS t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, NULL, 'gl'), (5, 6, 28, 'sd'), (2, 6, -22, 'knsih')
UPDATE t2 SET c = 'wkr' WHERE b < -9
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, NULL, 'q'), (2, 6, -2, NULL)
UPDATE t2 SET c = c || 'y', n = -3 WHERE n <= -25
INSERT INTO t3 (k, s) VALUES (20, 'qvlm')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'jkxxl' WHERE k >= 37
INSERT INTO t1 (id, v, name) VALUES (37, 34, 'nnht')
INSERT INTO t2 (a, b, n, c) VALUES (6, 2, -26, NULL), (3, 5, NULL, 'cbvg')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -3, NULL), (5, 5, -18, 'o'), (6, 4, -8, 'kudof')
UPDATE t1 SET v = v + 6, name = name || 'kp' WHERE NOT ((v IS NULL) AND (name IS NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = s || 'hiyh' WHERE ('wtj' || s <> 'by') AND (NOT (k % -3 >= -49))
UPDATE t2 SET n = n - 4, c = 'q' WHERE (b <= -38) AND (('ww' || c < 'vfu') AND (b + 1 <> -32))
COMMIT
SELECT k + 8 AS al0, k FROM t3 WHERE k * 2 > -28
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET v = v % -3 WHERE ((id <= v) OR (v < 20)) OR (v <> -7)
ROLLBACK
BEGIN
SELECT c, c, c FROM t2 WHERE ((n < b) OR (c IS NOT NULL)) AND ((b > n) AND (n < 50))
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, -8, 'o'), (5, 4, -19, 'fwe'), (6, 6, 13, NULL)
SELECT k AS al0 FROM t3
SELECT c, c, n AS al2 FROM t2 WHERE c IS NOT NULL
SELECT n - 1 FROM t2 WHERE (b <= n) OR (b <= b)
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT n, a AS al1 FROM t2
UPDATE t1 SET name = name || 'hal' WHERE NOT ((v - 1 <> 8) AND (name || 'zshr' >= 'ymlf'))
INSERT INTO t3 (k, s) VALUES (26, 'jlz')
SELECT k + 6 AS al0 FROM t3
DROP TABLE IF EXISTS t3
UPDATE t3 SET s = s || 'qjz' WHERE k * 3 >= 2
SELECT name, id - 4 AS al1 FROM t1 WHERE ((name <> name) OR (id IS NOT NULL)) AND (v < v)
INSERT INTO t1 (id, v, name) VALUES (27, -19, 'ytsjp')
SELECT c, a, n FROM t2 WHERE b IS NULL
DELETE FROM t1 WHERE v % 7 >= -15
UPDATE t3 SET s = s || 'zn'
SELECT * FROM t3 WHERE NOT ((k < 35) OR (s || 'kqd' = 'amg'))
COMMIT
BEGIN
DROP TABLE IF EXISTS t1
UPDATE t3 SET s = s || 'uvph'
INSERT INTO t3 (k, s) VALUES (4, 'awa'), (7, 'kujle')
UPDATE t2 SET c = 'biq'
COMMIT
BEGIN
DELETE FROM t1 WHERE NOT (name < name)
UPDATE t1 SET name = 'm' WHERE (v <= 49) AND (v + 3 < 29)
SELECT * FROM t3 WHERE (k < -44) OR ((k + 3 >= -15) AND (k = 21))
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 42, 'kswe'), (6, 0, -32, 'xcrt')
SELECT s, s, k FROM t3 WHERE k < k
SELECT * FROM t2 WHERE 'ckaq' > 'rvgn'
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, 7, 'r'), (4, 1, 22, 'gc')
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, -11, 'ljwi')
UPDATE t2 SET n = n + 6 WHERE a + 1 > 12
UPDATE t1 SET name = name || 'tagme' WHERE (NOT (v IS NULL)) OR (name IS NOT NULL)
SELECT n % 3 FROM t2 WHERE c = c
SELECT * FROM t3 WHERE NOT (NOT (k - 6 < 43))
COMMIT
BEGIN
SELECT k, k FROM t3
UPDATE t1 SET v = v % -3
SELECT n, b + 2, c FROM t2 WHERE NOT (c IS NOT NULL)
INSERT INTO t3 (k) VALUES (6), (24), (21)
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 'tmiqe')
UPDATE t3 SET s = s || 'rrvpy' WHERE (k + 3 > -44) AND (k > k)
SELECT c FROM t2
UPDATE t1 SET v = v % -3, name = name || 'vwl'
SELECT * FROM t1 WHERE v <= v
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (0, 32, 'mpe')
SELECT c, c, c FROM t2
SELECT id, 40 AS al1, v AS al2 FROM t1 WHERE NOT (name >= name)
INSERT INTO t3 (k) VALUES (25), (26), (16)
INSERT INTO t1 (id, v, name) VALUES (-2, -18, 'mqu')
UPDATE t3 SET s = s || 'vate' WHERE ((s > s) AND (k > k)) OR ((k = k) OR (s >= s))
UPDATE t1 SET v = v + 4, name = 'nhl'
SELECT * FROM t3 WHERE NOT ((s IS NULL) OR (k > k))
INSERT INTO t3 (k) VALUES (6)
SELECT c FROM t2 WHERE a IS NOT NULL
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, -42, 'ga')
BEGIN
UPDATE t1 SET v = v % 2 WHERE NOT ((v + 9 >= -26) OR (v * 2 <> 45))
INSERT INTO t1 (id, v, name) VALUES (3, NULL, 'czi')
INSERT INTO t2 (a, b, n, c) VALUES (2, 0, 46, 'czmx'), (5, 2, -43, 'qzqo'), (1, 5, 42, 'a')
INSERT INTO t3 (k) VALUES (24), (5)
INSERT INTO t1 (id, v, name) VALUES (24, 48, 'omyx'), (-2, 49, NULL), (26, -14, 'xub')
UPDATE t2 SET c = c || 'h', n = n - 7 WHERE NOT (c IS NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (16, -40, 'o'), (-2, -43, 'dnyan'), (20, 25, 'rmy')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v - 2
DELETE FROM t1 WHERE id >= -35
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, -43, 'fgz'), (2, 6, -11, 'zyl'), (4, 2, -33, 'zcz')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k, s) VALUES (23, 'fpitg'), (21, 'u'), (17, 'teh')
COMMIT
INSERT INTO t3 (k, s) VALUES (3, 'mfncy')
BEGIN
INSERT INTO t3 (k) VALUES (26)
DELETE FROM t1 WHERE name IS NOT NULL
UPDATE t2 SET c = c || 'pvu' WHERE n >= a
SELECT * FROM t1 WHERE (('e' || name <> 'qsslx') AND (id > id)) OR ((-8 < 13) AND (name = 'sr'))
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2
INSERT INTO t1 (id, v, name) VALUES (29, -16, 'zezx')
SELECT b / 2 AS al0, b % 7 AS al1, b AS al2 FROM t2
DELETE FROM t3 WHERE ((k IS NOT NULL) OR (k - 4 = 5)) OR (NOT (s IS NULL))
SELECT v FROM t1 WHERE NOT (v - 2 < 47)
INSERT INTO t3 (k, s) VALUES (17, 'fypc')
INSERT INTO t3 (k) VALUES (6), (24)
SELECT a FROM t2
SELECT c, c, b AS al2 FROM t2 WHERE a >= 3
ROLLBACK
UPDATE t1 SET v = 11, name = 'qv'
BEGIN
SELECT s FROM t3
UPDATE t2 SET c = c || 'ds', n = 42 WHERE c <= c
DELETE FROM t3
UPDATE t3 SET s = s || 'y' WHERE k <> k
UPDATE t1 SET v = 21, name = 'w' WHERE (name IS NULL) OR ((v < -36) OR (name <= name))
SELECT n AS al0, a AS al1, b % -3 FROM t2 WHERE (b + 3 < 27) AND ((c <> c) AND (b >= a))
INSERT INTO t1 (id, v, name) VALUES (-2, 0, NULL), (20, -50, 'bj')
COMMIT
DELETE FROM t1 WHERE name <> name
BEGIN
SELECT a AS al0 FROM t2 WHERE c IS NOT NULL
SELECT id, name FROM t1 WHERE ((v > v) AND (name < 'j')) OR (NOT (21 <> 19))
INSERT INTO t1 (id, v, name) VALUES (3, -11, 'lzyql')
DROP TABLE IF EXISTS t3
COMMIT
SELECT b AS al0, a + 3 FROM t2
BEGIN
INSERT INTO t1 (id, v, name) VALUES (10, -19, 'fq'), (29, -21, 'icjb')
UPDATE t1 SET name = 'b', v = v + 1 WHERE name IS NULL
SELECT * FROM t2
UPDATE t1 SET v = v - 8, name = name || 'f' WHERE name || 'k' >= 'trlcm'
UPDATE t2 SET n = n - 1 WHERE NOT (-5 >= 27)
DELETE FROM t1 WHERE 'iomca' || name = 'v'
INSERT INTO t1 (id, v, name) VALUES (40, 36, 'hqain')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b + 9 AS al0, b, c FROM t2 WHERE c <= c
SELECT k AS al0, k, s FROM t3
UPDATE t3 SET s = s || 'etwaj'
DROP TABLE IF EXISTS t2
SELECT id AS al0 FROM t1 WHERE name > 'r'
INSERT INTO t1 (id, v, name) VALUES (33, 34, 'td')
SELECT n, n % -3 AS al1, b AS al2 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 22, 'n'), (1, 0, -25, 'xvr')
UPDATE t2 SET n = n % 2, c = 'jxjox' WHERE c <= 'eax'
UPDATE t1 SET name = name || 'nqc'
COMMIT
BEGIN
UPDATE t2 SET c = c || 'dtqz' WHERE a IS NULL
INSERT INTO t3 (k) VALUES (29)
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (5, 'f')
SELECT * FROM t3 WHERE (('gk' || s > 'ysjxh') OR (k < k)) OR (NOT (s IS NOT NULL))
SELECT id % 2 AS al0, v AS al1, name FROM t1 WHERE name IS NULL
SELECT * FROM t2 WHERE c IS NOT NULL
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, 31, 'difyi'), (6, 2, -45, 'd')
UPDATE t1 SET v = v % 3
SELECT c, a FROM t2 WHERE (b <= b) AND (NOT (n < b))
UPDATE t3 SET s = s || 'lxke' WHERE -24 > -5
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 27, NULL)
UPDATE t3 SET s = 'nd' WHERE -3 <= 40
INSERT INTO t1 (id, v, name) VALUES (22, -45, 'a'), (28, -20, 'vj')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT s FROM t3 WHERE ((k * 3 < 33) OR (s <> s)) AND ((k < k) OR (s >= s))
UPDATE t1 SET v = v % 2
COMMIT
BEGIN
UPDATE t2 SET n = n % 3, c = 'ypuk'
UPDATE t1 SET v = v - 9, name = 'aohd' WHERE id = -28
INSERT INTO t1 (id, v, name) VALUES (3, 43, 'nc'), (8, -26, NULL), (1, 30, 'o')
SELECT * FROM t1 WHERE id <> v
SELECT * FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, NULL, 'jcc')
DELETE FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -38, 'y')
INSERT INTO t3 (k, s) VALUES (11, 'no'), (5, 'oye'), (9, 'o')
INSERT INTO t3 (k, s) VALUES (24, 'j'), (23, NULL), (25, 'wj')
INSERT INTO t1 (id, v, name) VALUES (-5, -7, NULL), (36, NULL, 'n'), (11, 25, 'u')
SELECT id AS al0, v + 8 AS al1 FROM t1 WHERE id <> v
DELETE FROM t2 WHERE 29 > -16
UPDATE t2 SET c = 'tb', n = n + 6 WHERE c || 'hxesp' <> 'gx'
ROLLBACK
UPDATE t2 SET c = c || 'mz', n = n + 2
BEGIN
INSERT INTO t3 (k, s) VALUES (28, 'izrnf'), (5, 'h')
DELETE FROM t3 WHERE NOT (NOT (k >= -22))
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
UPDATE t2 SET c = 'zg', n = n + 5 WHERE (('whw' || c = 't') OR (a + 1 <= -6)) OR ((c > c) AND (c >= c))
UPDATE t3 SET s = s || 'so' WHERE (('uizu' > 'ow') AND (s <> 'in')) OR (s || 'qtnk' = 'aavc')
SELECT c FROM t2 WHERE a < n
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -29, 'yws')
UPDATE t2 SET n = -38, c = 'mqpaa' WHERE b + 6 = -44
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT k, k + 7 AS al1, s FROM t3 WHERE k <> k
UPDATE t2 SET n = n - 5
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
SELECT id % 2 AS al0, v FROM t1
UPDATE t1 SET name = 'ek'
DELETE FROM t2 WHERE (NOT (c <= c)) OR (NOT ('mnzxz' || c = 'oqn'))
SELECT * FROM t2 WHERE a + 5 <> 31
SELECT id % 3 AS al0, v FROM t1 WHERE NOT ((v % -3 <> -30) OR (name <= name))
DELETE FROM t1
DELETE FROM t2
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t3 SET s = 'kvdb'
SELECT s, s, k FROM t3 WHERE s <= s
SELECT * FROM t2 WHERE ((n + 9 <> -15) OR (c IS NULL)) AND (a <= a)
UPDATE t1 SET name = NULL, v = -17 WHERE (NOT (13 <> -7)) OR (id - 3 <> -8)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (1, 4, 33, 'ob'), (0, 1, -24, 'u')
INSERT INTO t1 (id, v, name) VALUES (-5, -26, 'u'), (36, NULL, NULL)
INSERT INTO t1 (id, v, name) VALUES (8, NULL, 'gwaa'), (8, 28, 'rhrey')
INSERT INTO t1 (id, v, name) VALUES (6, NULL, NULL)
UPDATE t3 SET s = 'qz' WHERE k % 2 = -27
SELECT c, a, c FROM t2 WHERE ('y' <> 'i') OR (b IS NOT NULL)
DELETE FROM t3 WHERE NOT (NOT (k <= -30))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -12, 'ed'), (0, 5, -33, 'o'), (2, 1, -8, 'esxy')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT * FROM t3 WHERE k + 3 = 4
INSERT INTO t3 (k) VALUES (18), (24)
SELECT k, -33 AS al1, k - 4 AS al2 FROM t3
UPDATE t3 SET s = 'fv' WHERE k * 2 >= 8
UPDATE t2 SET n = n % -3, c = c || 'bab' WHERE NOT (NOT (c > 'lb'))
SELECT * FROM t1
SELECT b, a FROM t2
SELECT s, k AS al1, s FROM t3
UPDATE t2 SET n = -40 WHERE a = a
SELECT name FROM t1 WHERE name || 'dfc' <= 'w'
SELECT k AS al0, k % 7, k FROM t3 WHERE ((k > 44) AND (s >= s)) OR ((k % 2 <> 2) OR ('jrmec' || s > 'm'))
UPDATE t1 SET name = name || 'z', v = v % 2 WHERE NOT ((name >= name) AND (id + 2 >= 44))
COMMIT
BEGIN
SELECT k FROM t3 WHERE s < 'm'
DELETE FROM t2 WHERE (NOT (a < n)) AND (c IS NOT NULL)
UPDATE t3 SET s = s || 'imltq'
INSERT INTO t1 (id, v, name) VALUES (-2, -29, NULL)
DELETE FROM t3
DELETE FROM t2
INSERT INTO t3 (k, s) VALUES (28, 'qaf'), (4, NULL), (25, 'kxyaq')
DROP TABLE IF EXISTS t1
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t1 WHERE name = name
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t3 SET s = 'wswx' WHERE s > s
COMMIT
BEGIN
SELECT a, n AS al1 FROM t2 WHERE b + 1 < 19
INSERT INTO t2 (a, b, n, c) VALUES (0, 0, 29, 'raye')
INSERT INTO t3 (k, s) VALUES (12, 'noa'), (17, NULL)
INSERT INTO t1 (id, v, name) VALUES (34, -15, 'qkos')
SELECT c FROM t2 WHERE c < c
SELECT b FROM t2 WHERE NOT (c >= c)
SELECT a FROM t2 WHERE NOT (n < -14)
COMMIT
BEGIN
SELECT k - 7, k / -3 AS al1, 6 AS al2 FROM t3 WHERE k + 5 <= -29
INSERT INTO t1 (id, v, name) VALUES (24, 27, 'ie'), (13, 38, 'wvazv'), (31, 9, 'vs')
ROLLBACK
BEGIN
DELETE FROM t2 WHERE (b % 2 >= -50) AND ((c >= c) OR (b < 36))
SELECT * FROM t3
UPDATE t3 SET s = 'nd' WHERE s || 'j' = 'b'
DELETE FROM t2
SELECT name, v - 8 AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -32, 'n'), (3, 1, -16, 'mlbbs')
INSERT INTO t3 (k) VALUES (14), (5)
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, NULL, 'xompf')
COMMIT
BEGIN
UPDATE t1 SET v = v + 7
SELECT v FROM t1 WHERE v + 2 <> -45
UPDATE t2 SET n = n % 3
COMMIT
BEGIN
SELECT k, s, k FROM t3 WHERE k <= -17
UPDATE t1 SET name = name || 'ujqnb', v = v % 7 WHERE (name || 'jiimr' <> 'zsfgk') OR ((v - 5 <= -37) OR (id + 6 >= -50))
INSERT INTO t1 (id, v, name) VALUES (6, -31, 'bmvig')
UPDATE t2 SET c = 'uxis', n = n + 7 WHERE NOT (n = 36)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 40, 'wxn')
INSERT INTO t3 (k, s) VALUES (20, 'qstk')
SELECT id FROM t1
SELECT v, name, id + 7 AS al2 FROM t1 WHERE (v - 5 > -16) AND (NOT (name IS NULL))
SELECT v / -3 FROM t1 WHERE (NOT (id * 2 <= -4)) AND (id IS NULL)
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'a' WHERE ('cev' < 'zbsfi') OR (NOT ('rpb' || s <> 'cs'))
UPDATE t2 SET n = -28 WHERE NOT ((n >= a) OR ('uehcc' || c >= 'aer'))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT v AS al0, id / 3 AS al1, id FROM t1
UPDATE t1 SET name = 'zgqe' WHERE v <> -18
COMMIT
BEGIN
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (38, 33, 'c')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT n / 2 AS al0, -9 AS al1 FROM t2 WHERE NOT (n IS NULL)
COMMIT
BEGIN
DELETE FROM t3 WHERE (('cgqn' = 'roehg') AND (s || 'lquo' = 'v')) AND (k <= k)
UPDATE t2 SET n = n - 3, c = NULL WHERE (c IS NULL) OR (b >= a)
INSERT INTO t1 (id, v, name) VALUES (25, 49, 'wm')
SELECT k, s FROM t3
INSERT INTO t1 (id, v, name) VALUES (19, -2, 'tjx'), (0, 6, 'xxml')
DELETE FROM t3 WHERE s IS NOT NULL
SELECT * FROM t1 WHERE id < 41
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
DELETE FROM t3 WHERE -4 = 22
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -40, 'aaj'), (3, 1, 46, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 25, 'kj'), (1, 6, -3, 'o'), (1, 1, -33, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, NULL, 'xhn'), (3, 3, -31, NULL), (2, 0, -34, NULL)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, -16, 'o'), (5, 3, -17, NULL)
SELECT k, k FROM t3 WHERE NOT (k = -35)
DELETE FROM t2 WHERE c < c
INSERT INTO t3 (k, s) VALUES (5, 'vn')
COMMIT
SELECT * FROM t3 WHERE ((k = -12) OR (s = 'as')) OR (s > s)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = name || 'nr', v = v % -3 WHERE id <= v
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -44, 'p'), (4, 5, 31, 'an')
UPDATE t3 SET s = 'guvr' WHERE (NOT (s || 'gzhgd' <> 'b')) OR ('fr' <= 'l')
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, 28, 'iokfr'), (0, 5, -34, 'ol')
UPDATE t2 SET c = c || 'coml', n = n + 7
UPDATE t1 SET v = v + 4 WHERE v <= -26
INSERT INTO t1 (id, v, name) VALUES (36, -24, 'lmn')
INSERT INTO t3 (k, s) VALUES (1, 'hqo'), (29, 'zsh'), (23, 'qtk')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 3, -4, 'l'), (3, 5, -3, NULL), (5, 0, -38, 'lcbe')
INSERT INTO t3 (k, s) VALUES (15, 'njxty'), (6, 'qubwd'), (7, 'uumn')
SELECT v AS al0 FROM t1
UPDATE t1 SET v = v - 1
SELECT * FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, -31, 'pea'), (2, 6, 32, 'mju'), (6, 5, 47, NULL)
UPDATE t2 SET c = 'rki', n = n % 3 WHERE c > c
UPDATE t2 SET n = n + 8, c = 'nkl' WHERE n + 6 <> 27
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, NULL, 'vla'), (0, 3, -38, 'yvfa'), (5, 4, 44, 'xwja')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET name = 'fqjg' WHERE NOT (name IS NOT NULL)
SELECT c FROM t2 WHERE (n % -3 <= -5) AND (c || 'cx' = 'ym')
UPDATE t1 SET v = 2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t1 SET v = v - 5 WHERE v = -28
INSERT INTO t3 (k, s) VALUES (26, 'qgte'), (13, 'nf'), (8, 'n')
UPDATE t1 SET name = 'oiadt' WHERE (id = -7) AND (id >= id)
SELECT * FROM t1
INSERT INTO t3 (k, s) VALUES (14, 'cx'), (3, 'agvqb'), (15, 'lzw')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t1 SET name = 'vaclm'
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 1, 5, 'w'), (3, 4, 36, 'fl'), (3, 0, 6, 'htv')
DELETE FROM t2 WHERE 'mclri' || c <> 'kjnwt'
SELECT * FROM t3 WHERE (('xi' || s > 'om') AND (-20 > 15)) AND (k + 1 >= 5)
SELECT * FROM t1 WHERE 36 = 47
INSERT INTO t1 (id, v, name) VALUES (37, -9, 'tqof'), (7, -27, 'rw'), (0, -34, 'lurj')
UPDATE t1 SET name = 'ozl', v = v - 1
DELETE FROM t3 WHERE (NOT (k <> -33)) AND ((k % 2 >= 45) AND (k <> k))
SELECT c FROM t2
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, NULL, 'ofwir'), (2, 1, NULL, 'crh'), (0, 4, 44, 'yu')
SELECT v + 8, id FROM t1 WHERE name = name
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, NULL, 'v'), (3, 5, -35, NULL)
DELETE FROM t1
DELETE FROM t1
DELETE FROM t3 WHERE ((k IS NULL) AND (s || 'uzs' <= 'yqird')) AND (s <= s)
SELECT * FROM t1 WHERE (('f' <> 'mdv') OR (v > id)) OR ((id = -12) AND ('gnq' >= 'hpxl'))
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (24, 'nr')
SELECT b % 3 AS al0 FROM t2
COMMIT
UPDATE t1 SET v = v + 6, name = 'mzt' WHERE name >= name
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE s < 'l'
COMMIT
BEGIN
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
DELETE FROM t2 WHERE NOT (c <> c)
SELECT * FROM t1
SELECT name, name, id FROM t1 WHERE 44 <> -41
COMMIT
UPDATE t1 SET v = 26 WHERE id <> v
UPDATE t1 SET name = 'ndsal'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT b, b + 3 FROM t2 WHERE ((a > n) AND (c = c)) AND (c <> c)
UPDATE t2 SET c = 'jpu', n = 36 WHERE (NOT (n >= a)) AND (c > c)
UPDATE t3 SET s = 'md'
SELECT k + 4, s FROM t3
SELECT * FROM t1 WHERE name <> name
COMMIT
BEGIN
DELETE FROM t3 WHERE ('mlv' <> 'tcxve') OR (NOT (k IS NULL))
INSERT INTO t1 (id, v, name) VALUES (37, -12, NULL)
SELECT id FROM t1 WHERE v + 7 > -35
ROLLBACK
UPDATE t1 SET name = 'dsd', v = v - 3 WHERE NOT (-37 <= 36)
BEGIN
INSERT INTO t3 (k, s) VALUES (30, 're'), (13, 'a'), (29, 'a')
SELECT * FROM t1 WHERE NOT ((name = name) OR (id >= -24))
UPDATE t2 SET n = n - 3, c = 'njg' WHERE (NOT (n >= a)) AND ((n + 6 >= 34) AND (b * 2 <> -22))
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, -48, NULL), (4, 5, NULL, 'rqhi')
DELETE FROM t2
COMMIT
BEGIN
DELETE FROM t3 WHERE (k >= 31) OR (s > s)
UPDATE t1 SET v = 0 WHERE v + 4 = 23
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (14, 'nxjqq'), (18, 'rr'), (17, 'xtq')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = s || 'vtyzd' WHERE (NOT ('ihycm' || s < 'l')) AND (NOT (s >= s))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (23, -44, 'ffpjg'), (1, 15, 'jkj'), (6, -44, 'p')
INSERT INTO t1 (id, v, name) VALUES (24, -24, 'bu')
INSERT INTO t1 (id, v, name) VALUES (30, -19, 'lb'), (-1, -3, 'r'), (34, 25, 'vw')
SELECT * FROM t3
SELECT k % 3, s, k - 5 AS al2 FROM t3
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT * FROM t1
SELECT * FROM t1 WHERE (('hujqa' || name = 'wnna') AND (v IS NOT NULL)) OR ((-49 > 17) OR (name IS NOT NULL))
SELECT k, k, k % 7 FROM t3 WHERE NOT ((s < 'gnj') OR (s > 'wkif'))
DELETE FROM t2 WHERE (a IS NOT NULL) AND (('thdm' || c >= 's') AND ('a' <= 'fyz'))
SELECT * FROM t2 WHERE NOT (c IS NOT NULL)
COMMIT
BEGIN
SELECT c, a + 9 FROM t2 WHERE NOT ((a IS NULL) AND (b <= a))
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -17, 'gz')
INSERT INTO t3 (k, s) VALUES (9, 'mmtk'), (3, 'fpzzd'), (19, 'kx')
INSERT INTO t2 (a, b, n, c) VALUES (3, 1, 45, 'n'), (2, 1, 23, 'hk')
SELECT a, n AS al1, c FROM t2 WHERE (c <> c) OR (NOT (-27 = -38))
SELECT n AS al0, b, a FROM t2 WHERE (a % 3 <> 23) OR (NOT (n <= a))
DELETE FROM t2 WHERE c >= 'ns'
DELETE FROM t3
UPDATE t2 SET c = c || 'd', n = -26 WHERE NOT (NOT (a > 2))
COMMIT
BEGIN
UPDATE t3 SET s = 'm' WHERE s IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -37, NULL), (5, 2, NULL, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, -32, 'hg'), (5, 6, NULL, 'wvd')
INSERT INTO t1 (id, v, name) VALUES (34, 45, 'rlqpy'), (33, -10, NULL)
INSERT INTO t3 (k, s) VALUES (23, 'ik'), (12, 'hoo')
DELETE FROM t2 WHERE c >= c
INSERT INTO t3 (k, s) VALUES (2, NULL), (2, 'w'), (20, 'qpfi')
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT b, c FROM t2 WHERE n = n
UPDATE t1 SET v = v + 8, name = name || 'opxl' WHERE NOT ((id - 6 <> -16) AND (-10 > -12))
COMMIT
BEGIN
UPDATE t2 SET c = c || 'jzhm' WHERE NOT (NOT (n - 7 = -21))
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, 24, 'x'), (0, 6, -47, 'ayeya')
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 24, 'yjlq'), (0, 3, 8, 'xpn'), (2, 6, 0, 'khmpz')
UPDATE t1 SET name = 'c' WHERE (NOT (name IS NOT NULL)) OR (name <= name)
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, 2, 'jdpf')
UPDATE t1 SET v = -25 WHERE id >= 26
INSERT INTO t3 (k, s) VALUES (0, 'bgxy')
ROLLBACK
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t2 WHERE (NOT (c = c)) AND (c > 'zwh')
UPDATE t2 SET n = n + 6 WHERE (a <> a) OR (a IS NOT NULL)
DELETE FROM t3 WHERE s IS NULL
INSERT INTO t3 (k, s) VALUES (30, 'nlqjf'), (4, 'qrmw')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, NULL, 'pm'), (2, 5, -50, 'khner')
UPDATE t1 SET name = 'hi'
UPDATE t2 SET n = -5, c = 'hgd' WHERE NOT ((b - 2 < -14) OR (c IS NULL))
SELECT a FROM t2 WHERE (b >= n) OR (b % -3 = 7)
DROP TABLE IF EXISTS t3
SELECT b FROM t2 WHERE (c < c) AND ((b + 9 > 17) AND (c || 'sqfzj' > 'mgjqb'))
SELECT * FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DROP TABLE IF EXISTS t3
SELECT s, k + 8 AS al1 FROM t3
DELETE FROM t3 WHERE s > s
INSERT INTO t1 (id, v, name) VALUES (-1, -6, 'hcj'), (40, -45, 'l')
DELETE FROM t3 WHERE ((k IS NOT NULL) OR (k <> k)) AND (s IS NULL)
DROP TABLE t1
ROLLBACK
BEGIN
UPDATE t1 SET v = v % 2, name = name || 'k'
INSERT INTO t3 (k, s) VALUES (21, 'ujz'), (26, 'ly'), (26, 'wxff')
UPDATE t1 SET name = name || 'zb' WHERE ((v <> id) AND (name >= 'phtzn')) OR ((34 < -47) AND (id = id))
ROLLBACK
BEGIN
UPDATE t2 SET n = n + 3, c = c || 'eshee'
INSERT INTO t1 (id, v, name) VALUES (14, -48, NULL), (30, -24, 'vy')
SELECT * FROM t3 WHERE k * 2 > 29
DELETE FROM t1 WHERE v * 3 >= -3
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 35, 'utof')
UPDATE t3 SET s = 'g' WHERE (s IS NOT NULL) OR ((k - 3 = -23) AND (s <> s))
SELECT n FROM t2 WHERE c >= c
COMMIT
UPDATE t2 SET c = 'iy'
INSERT INTO t3 (k) VALUES (13)
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 4, 'coiu'), (0, 1, 2, NULL)
COMMIT
BEGIN
UPDATE t1 SET v = -2, name = 'gztyj' WHERE ((name < name) AND (v <= v)) OR (NOT (name <> name))
SELECT n - 2 AS al0, b FROM t2
SELECT a FROM t2
SELECT b / 2, c, c FROM t2 WHERE b % -3 = -4
SELECT * FROM t2 WHERE ((b <= 32) AND (a <= -37)) OR (b <= a)
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, NULL, 'gplih'), (3, 1, NULL, 'tsm'), (0, 0, -1, 'n')
UPDATE t1 SET v = v + 5, name = name || 'ocd' WHERE 18 <> 37
SELECT k, k, k + 9 FROM t3 WHERE s || 'xod' >= 'y'
INSERT INTO t3 (k) VALUES (2), (7), (17)
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, 9, 'ol'), (5, 4, NULL, 'b'), (3, 6, -26, NULL)
UPDATE t3 SET s = 'o' WHERE k IS NOT NULL
UPDATE t2 SET c = 'oajsa' WHERE NOT (b >= 29)
COMMIT
BEGIN
DROP TABLE IF EXISTS t3
SELECT id AS al0, v / 2 AS al1, v FROM t1 WHERE ((name > name) OR (id = -23)) AND ((v * 3 <= 21) OR (v > id))
UPDATE t3 SET s = 'pi'
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, 39, 's'), (2, -29, 'l'), (34, -34, 'hqmym')
SELECT b, b AS al1 FROM t2
INSERT INTO t1 (id, v, name) VALUES (7, -5, 'rwxn'), (16, NULL, 'k'), (22, -37, 'kxyon')
INSERT INTO t2 (a, b, n, c) VALUES (2, 1, 24, NULL), (0, 4, -21, NULL), (1, 3, -41, 'y')
SELECT c, c, n - 9 FROM t2
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t2 SET n = -32
SELECT a % 3 AS al0, c FROM t2 WHERE b <> b
ROLLBACK
BEGIN
SELECT c FROM t2
SELECT n, c FROM t2 WHERE (n IS NULL) OR (c IS NOT NULL)
INSERT INTO t1 (id, v, name) VALUES (12, 21, 'kovc')
UPDATE t1 SET name = 'xdc', v = v % 2 WHERE (NOT (v < -22)) OR (name < name)
DELETE FROM t3 WHERE 'ogzw' || s < 'syu'
SELECT k % 7, 35 AS al1 FROM t3
UPDATE t2 SET n = -31 WHERE (NOT (a >= a)) OR ((c = c) OR (n IS NOT NULL))
SELECT c, b FROM t2 WHERE c || 'jvbp' < 'rfu'
INSERT INTO t3 (k, s) VALUES (19, 'ir')
UPDATE t1 SET v = v % 3 WHERE (id - 7 >= -6) AND ((name >= name) OR (v - 1 <= 48))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (6, 4, -14, NULL), (1, 4, 14, NULL)
SELECT a / 7, b AS al1, n AS al2 FROM t2 WHERE (NOT (c IS NULL)) OR ((c <= c) AND ('yi' < 'xluuy'))
DELETE FROM t2 WHERE c = c
INSERT INTO t3 (k, s) VALUES (5, NULL), (13, 'clrq'), (26, 'hggr')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT k + 3 AS al0, s, k AS al2 FROM t3 WHERE NOT (s || 'n' < 'h')
UPDATE t2 SET c = c || 'qrko', n = n % 2 WHERE (n IS NULL) OR (a < 21)
INSERT INTO t1 (id, v, name) VALUES (8, 47, 'xttcn')
UPDATE t1 SET name = 'iifsd', v = v % -3 WHERE id IS NULL
INSERT INTO t1 (id, v, name) VALUES (0, -17, 'tjcaq')
INSERT INTO t3 (k, s) VALUES (21, 'hj'), (23, NULL), (13, 'nz')
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t2 SET c = 'h', n = n - 4 WHERE (b IS NOT NULL) OR (('e' >= 'wozei') OR (c <= c))
UPDATE t2 SET n = n - 1, c = 'qkdr' WHERE c IS NOT NULL
DELETE FROM t3 WHERE (k - 4 < 24) AND (NOT (k > -39))
SELECT * FROM t3
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
INSERT INTO t3 (k, s) VALUES (10, 'a'), (14, 'r'), (17, 'uwqmf')
SELECT k FROM t3 WHERE s > s
UPDATE t3 SET s = s || 'sw' WHERE (s <> s) AND (k - 2 > 24)
SELECT * FROM t3 WHERE NOT (k < 40)
DELETE FROM t3 WHERE k * 2 > 26
DELETE FROM t2 WHERE NOT (c IS NULL)
COMMIT
BEGIN
DELETE FROM t2 WHERE NOT (c IS NULL)
SELECT b AS al0, a AS al1 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -23, 'l'), (1, 2, 36, 'h'), (5, 4, 43, 'ge')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT n, b FROM t2 WHERE NOT ((a >= n) AND (b <> b))
UPDATE t3 SET s = 'qdc' WHERE ((k = 4) AND (k = -33)) OR (NOT (k <> k))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, NULL, 'yf')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (28, NULL, 'xnxs')
UPDATE t2 SET c = c || 'oc'
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
DELETE FROM t2 WHERE c <= c
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t3 SET s = 'hz' WHERE ((k * 3 > -2) AND (s <> 'yej')) OR (s IS NOT NULL)
UPDATE t1 SET name = name || 't', v = v % 2 WHERE NOT (id = v)
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, -24, 'v'), (0, 2, 4, 'd')
SELECT s, k, s FROM t3 WHERE k = k
INSERT INTO t3 (k, s) VALUES (22, 'qhx')
SELECT * FROM t1 WHERE id IS NOT NULL
UPDATE t2 SET n = n % 2, c = 'fzha' WHERE c IS NULL
DELETE FROM t1 WHERE NOT ((name >= name) AND (name <> name))
INSERT INTO t3 (k, s) VALUES (29, 'azjsv'), (25, 'fhhd')
COMMIT
SELECT k AS al0, k + 7 AS al1 FROM t3
BEGIN
DROP TABLE t2
INSERT INTO t1 (id, v, name) VALUES (4, -32, 'p'), (8, 21, 'ezfgk'), (-3, 34, 'cwn')
INSERT INTO t3 (k, s) VALUES (18, 'vdeim'), (6, 'tovg')
INSERT INTO t1 (id, v, name) VALUES (35, -38, 'v'), (21, -11, 'yyf')
DELETE FROM t1
UPDATE t2 SET n = n % -3, c = c || 'hnt'
COMMIT
BEGIN
SELECT s, k AS al1, k / 3 FROM t3 WHERE k = k
SELECT s FROM t3 WHERE k IS NULL
DELETE FROM t2 WHERE c IS NULL
UPDATE t3 SET s = s || 'f'
INSERT INTO t3 (k) VALUES (19)
UPDATE t3 SET s = s || 'ycwvi' WHERE (k IS NOT NULL) AND ((s >= s) AND (s >= s))
SELECT id FROM t1 WHERE NOT ((v >= 35) AND (name <> 'gtm'))
INSERT INTO t1 (id, v, name) VALUES (36, -49, 'rzjc'), (33, -50, 'bvd'), (0, NULL, 'kxuvr')
SELECT name, name FROM t1 WHERE (name = name) AND ((name IS NOT NULL) AND (id % 7 > 3))
ROLLBACK
BEGIN
SELECT 36 FROM t1 WHERE (id <= v) OR ((id - 1 >= 49) OR (name || 'sm' = 'x'))
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT b, b, b - 2 FROM t2
INSERT INTO t1 (id, v, name) VALUES (25, -9, 'b'), (12, -24, NULL), (37, 11, NULL)
COMMIT
INSERT INTO t1 (id, v, name) VALUES (9, 3, NULL), (-4, 28, 'p'), (40, -24, NULL)
BEGIN
UPDATE t1 SET v = -17, name = 'mmj'
INSERT INTO t1 (id, v, name) VALUES (23, 26, 's')
SELECT b - 6 AS al0 FROM t2
DELETE FROM t2 WHERE NOT (NOT (a IS NOT NULL))
COMMIT
BEGIN
UPDATE t3 SET s = s || 'vi' WHERE (k - 8 < -21) OR (s < s)
INSERT INTO t2 (a, b, n, c) VALUES (3, 0, -44, 'iq'), (5, 3, -40, 'l'), (6, 2, 30, 'ol')
SELECT * FROM t2 WHERE n > b
INSERT INTO t3 (k, s) VALUES (17, 'gfep')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
UPDATE t3 SET s = s || 'mnjvs'
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, 41, 'zwwf'), (3, 2, NULL, 'tkfzr'), (6, 1, -46, 'zc')
INSERT INTO t1 (id, v, name) VALUES (-4, 41, 'mt'), (14, 10, 'rt')
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, -24, 'tnf'), (2, 3, 44, 'qhh'), (4, 2, 31, 'kdc')
BEGIN
UPDATE t2 SET c = 'gh', n = n % 7 WHERE 'nhhrk' || c <= 'xmyjt'
DELETE FROM t3 WHERE NOT (k IS NULL)
INSERT INTO t3 (k, s) VALUES (24, 'iecc')
INSERT INTO t1 (id, v, name) VALUES (1, 36, NULL), (34, 14, 'ihph')
INSERT INTO t2 (a, b, n, c) VALUES (6, 3, NULL, 'pby')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t3 SET s = 'xmbcy'
SELECT v, name, name FROM t1 WHERE (NOT (name IS NULL)) AND (name || 'pdiw' = 'mvh')
UPDATE t2 SET c = c || 'w', n = -44 WHERE n IS NULL
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = 'mzarx' WHERE v - 2 >= 37
UPDATE t1 SET name = 'hj', v = v % 2
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, 15, 'najwz')
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (6, 5, -36, NULL), (2, 5, 6, 'ku')
UPDATE t1 SET v = -4 WHERE name || 'zbg' < 'cb'
UPDATE t1 SET name = 'syzhw', v = 14 WHERE (NOT (name IS NULL)) AND (NOT (name < name))
COMMIT
BEGIN
UPDATE t2 SET n = n % 2, c = c || 'wnhek' WHERE b * 2 < 21
INSERT INTO t1 (id, v, name) VALUES (33, -23, NULL), (-3, 40, 'k'), (15, 44, NULL)
CREATE INDEX IF NOT EXISTS t1_v ON t1 (v)
SELECT * FROM t3 WHERE k - 2 > -18
SELECT * FROM t1 WHERE id <= id
SELECT * FROM t3
SELECT b FROM t2 WHERE (a + 2 > 16) AND ((n = 34) AND (n < 23))
SELECT -39, k - 9, k FROM t3 WHERE NOT (s > 'qw')
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (8), (11)
INSERT INTO t3 (k, s) VALUES (8, 've'), (1, 'vnaqf'), (6, 'chl')
COMMIT
BEGIN
UPDATE t1 SET name = name || 'rb', v = 5 WHERE NOT (name <= name)
SELECT s, k, k FROM t3
SELECT name, name, v + 3 AS al2 FROM t1 WHERE v + 7 <> -45
INSERT INTO t2 (a, b, n, c) VALUES (0, 5, 14, NULL)
UPDATE t1 SET v = v - 9, name = name || 'vfkut' WHERE NOT ((v < v) OR (v >= v))
CREATE INDEX IF NOT EXISTS t1_name_v ON t1 (name, v)
UPDATE t1 SET v = -22, name = name || 'c'
SELECT k, k - 6 AS al1, k FROM t3 WHERE NOT ((s IS NULL) AND (k = k))
SELECT * FROM t3
COMMIT
INSERT INTO t3 (k) VALUES (15)
BEGIN
INSERT INTO t3 (k, s) VALUES (12, 'x'), (17, 'epw')
SELECT * FROM t2 WHERE (n IS NULL) OR (c >= c)
INSERT INTO t2 (a, b, n, c) VALUES (4, 0, -31, 'noee')
DROP TABLE t1
INSERT INTO t1 (id, v, name) VALUES (38, NULL, 'oe'), (5, -28, 'ijvq'), (4, 27, NULL)
SELECT k + 2, k FROM t3 WHERE s || 'mgtc' <= 'b'
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, NULL, 'jqk'), (1, 6, 3, 'qb')
SELECT id % 7 AS al0 FROM t1 WHERE name < name
SELECT * FROM t2
SELECT * FROM t3
SELECT id, v FROM t1 WHERE NOT ((name || 'cywv' < 'dgbfc') OR (id = v))
COMMIT
BEGIN
SELECT * FROM t2 WHERE 11 >= 40
UPDATE t3 SET s = s || 'sm' WHERE NOT (k = k)
SELECT * FROM t1
SELECT * FROM t1 WHERE v IS NULL
DELETE FROM t1 WHERE (NOT (name < name)) OR (NOT ('o' <> 'm'))
DELETE FROM t1 WHERE (v + 9 = -25) OR (v IS NULL)
COMMIT
BEGIN
SELECT v FROM t1 WHERE name < name
SELECT id AS al0, v - 1 FROM t1
DELETE FROM t2 WHERE (NOT (a < b)) AND (NOT (c <> 'qwrvc'))
SELECT k - 1 AS al0, k + 6 AS al1 FROM t3
SELECT name, v AS al1, id FROM t1 WHERE name >= name
INSERT INTO t1 (id, v, name) VALUES (-4, NULL, 'jkmh'), (32, 29, 'dyg'), (33, 3, NULL)
UPDATE t3 SET s = 'mvxf' WHERE (k IS NULL) OR ((k < k) OR (k < 17))
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -36, 'lj')
SELECT * FROM t2 WHERE NOT ((b = a) OR (c < c))
INSERT INTO t1 (id, v, name) VALUES (11, 36, 'gvxw'), (26, 12, 'yanh')
DELETE FROM t3 WHERE NOT ((k >= -11) OR (s IS NULL))
INSERT INTO t3 (k, s) VALUES (26, 'qley'), (5, 's')
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (25, 30, 'fnp')
INSERT INTO t2 (a, b, n, c) VALUES (4, 1, 7, 'fawbn'), (5, 3, 8, 'n'), (2, 1, NULL, 'zqrr')
UPDATE t3 SET s = s || 'sh' WHERE 'l' || s <= 'nxi'
INSERT INTO t1 (id, v, name) VALUES (19, 6, 'lfmnp')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, NULL, 'rtfyp'), (1, 5, -26, NULL)
SELECT c, a FROM t2 WHERE (a % 2 > 29) AND (NOT (b % 3 <> -23))
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t1 (id, v, name) VALUES (15, -19, 'dk'), (31, -3, NULL)
INSERT INTO t3 (k, s) VALUES (18, 'ae')
COMMIT
SELECT -41 AS al0 FROM t3 WHERE NOT (s > 'v')
INSERT INTO t2 (a, b, n, c) VALUES (3, 2, 45, 'xc'), (2, 4, -32, 'cpjlb'), (1, 2, -45, 'uydk')
INSERT INTO t1 (id, v, name) VALUES (33, 37, 'v'), (13, -27, 'bkpm'), (26, 28, NULL)
BEGIN
SELECT v AS al0, v + 2 AS al1 FROM t1 WHERE NOT ((name || 'sa' > 'q') AND (id + 9 > -5))
SELECT n FROM t2 WHERE (c < c) AND (c || 'eu' <= 'ywiad')
UPDATE t1 SET name = name || 'vdp'
UPDATE t1 SET name = name || 'iqkv' WHERE -4 <= -26
INSERT INTO t3 (k) VALUES (19)
INSERT INTO t1 (id, v, name) VALUES (19, 7, 'dlo')
UPDATE t3 SET s = 'qzjl' WHERE (('yka' || s = 'nwtfz') AND (k >= k)) AND (NOT (k IS NOT NULL))
UPDATE t3 SET s = 'vwi'
COMMIT
BEGIN
DELETE FROM t2 WHERE ((a <= -4) AND (a IS NULL)) OR (NOT ('trff' >= 'uhnt'))
DELETE FROM t2 WHERE (NOT (c = c)) OR (c = 'yb')
UPDATE t3 SET s = s || 'v' WHERE k > -9
UPDATE t2 SET c = 'dhhn', n = n % -3 WHERE NOT (b IS NULL)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
SELECT a FROM t2 WHERE c = c
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 6, -48, 'clhlc')
BEGIN
UPDATE t2 SET n = n + 3 WHERE c >= c
SELECT k - 3 AS al0, -33, k FROM t3 WHERE k IS NULL
DROP TABLE IF EXISTS t2
INSERT INTO t1 (id, v, name) VALUES (27, -35, 'saj')
SELECT a FROM t2 WHERE n <= -26
COMMIT
INSERT INTO t3 (k, s) VALUES (10, 'wpy'), (9, 'aqrt'), (17, 'q')
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (5, 1, -19, 'qdmy'), (0, 6, 3, 'zx'), (1, 1, NULL, 'tdi')
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, 39, 'dkm'), (4, 2, -5, 'epcqz'), (6, 1, NULL, 'yu')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t3 SET s = s || 'gtdc' WHERE NOT (s = s)
INSERT INTO t3 (k, s) VALUES (27, 'hw'), (28, 'lhto'), (8, 'b')
INSERT INTO t2 (a, b, n, c) VALUES (5, 3, NULL, NULL), (1, 2, 30, 'da'), (6, 0, 6, 'e')
INSERT INTO t3 (k) VALUES (8)
INSERT INTO t1 (id, v, name) VALUES (39, 18, NULL), (-3, 19, 'h')
COMMIT
SELECT a AS al0, c FROM t2 WHERE n IS NOT NULL
BEGIN
DELETE FROM t1 WHERE 'rn' <> 'htjo'
SELECT c, -50 AS al1 FROM t2
DELETE FROM t1
SELECT * FROM t2
INSERT INTO t1 (id, v, name) VALUES (28, 47, 'hw'), (22, -47, 'gn')
UPDATE t3 SET s = 'ezys' WHERE (k > k) AND (k >= -4)
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t3 (k, s) VALUES (11, 'o')
UPDATE t3 SET s = s || 'ufipb' WHERE k <= k
UPDATE t2 SET n = n % -3
SELECT name FROM t1 WHERE NOT (v < 18)
SELECT v FROM t1 WHERE (id <> v) AND ((name = 'kfkki') OR (v = -33))
COMMIT
SELECT id, name FROM t1 WHERE ((id < 45) OR (name || 'f' <= 'e')) OR ('bou' || name <> 'hzeo')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, -24, 'mupu')
DELETE FROM t2 WHERE (NOT ('m' || c <= 'ba')) AND (b IS NOT NULL)
BEGIN
UPDATE t1 SET name = 'bsxr' WHERE ((name <> name) OR ('pbuue' <= 'v')) AND ((id - 1 <> -30) AND (v > 23))
SELECT n FROM t2 WHERE c > c
DELETE FROM t2 WHERE a = n
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, NULL, 'p')
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, NULL, NULL), (6, 0, NULL, 'pvv')
SELECT * FROM t2 WHERE n * 3 <> 37
SELECT k + 7, k, 21 FROM t3
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (22, NULL, 'xcxqb')
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t3
UPDATE t3 SET s = s || 'sv'
SELECT id FROM t1 WHERE (name IS NOT NULL) OR ((v <= id) AND (v * 2 >= 9))
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (25, 'wzva'), (5, 'dv')
INSERT INTO t1 (id, v, name) VALUES (32, -20, 'hvfxk')
CREATE INDEX IF NOT EXISTS t3_s ON t3 (s)
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t1 (id, v, name) VALUES (27, -26, 'ijb')
INSERT INTO t3 (k, s) VALUES (3, 'vvj'), (30, 'dxdb'), (25, 'rf')
INSERT INTO t2 (a, b, n, c) VALUES (2, 5, 17, 'xq'), (3, 2, 21, 'sf')
SELECT n - 3 AS al0 FROM t2 WHERE ('cw' || c > 'u') OR ((n >= a) AND (n > b))
DELETE FROM t1 WHERE name < name
COMMIT
BEGIN
SELECT k - 4 AS al0, s, k FROM t3 WHERE NOT (NOT (k >= k))
DELETE FROM t1 WHERE NOT (id - 5 = 11)
SELECT 38, v AS al1, id FROM t1
ROLLBACK
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -43, 'xgf'), (2, 2, -12, 'stx')
DELETE FROM t1 WHERE ((v % -3 <= 35) AND (-37 >= -35)) OR ((-36 > -7) AND (name <> name))
INSERT INTO t3 (k) VALUES (14), (24), (16)
SELECT v, name, name FROM t1 WHERE (name IS NULL) AND (v <= 16)
INSERT INTO t1 (id, v, name) VALUES (3, -17, 'oefbn'), (12, -12, 'naqgb')
SELECT c, n % -3, b FROM t2 WHERE (c >= 'fqxtx') AND ((n >= b) OR (b < a))
DELETE FROM t2 WHERE NOT (c > c)
COMMIT
SELECT * FROM t1
BEGIN
SELECT k, k AS al1 FROM t3 WHERE s IS NOT NULL
INSERT INTO t1 (id, v, name) VALUES (11, -29, 'ydlq'), (30, -35, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 6, -47, 'wdpog'), (4, 2, -41, 'crxif'), (4, 0, -38, 'mrt')
DELETE FROM t3 WHERE k + 3 = -8
UPDATE t3 SET s = s || 'akhy'
UPDATE t2 SET n = n % -3 WHERE a > b
COMMIT
BEGIN
INSERT INTO t3 (k) VALUES (6), (1)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'aw' WHERE s || 'hxss' <> 'ctr'
UPDATE t3 SET s = 'l'
UPDATE t1 SET name = NULL, v = v + 9 WHERE 'nfyfi' > 'n'
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
INSERT INTO t2 (a, b, n, c) VALUES (4, 2, 36, 'pzt')
SELECT a, -16 AS al1 FROM t2
INSERT INTO t3 (k) VALUES (19)
SELECT id + 4, name FROM t1 WHERE v <> id
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (3, 4, NULL, 'nlyw'), (0, 0, -28, 'ggh')
BEGIN
UPDATE t2 SET n = n - 5 WHERE c <> c
SELECT id, -35 AS al1 FROM t1 WHERE name = name
INSERT INTO t3 (k) VALUES (18), (20), (7)
INSERT INTO t3 (k, s) VALUES (11, 'ip'), (25, 'dmrzw'), (22, 'o')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT v + 3 AS al0 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (6, 0, 29, 'ekno'), (3, 5, 41, 'eyhlc'), (4, 3, 5, 'vgif')
UPDATE t2 SET c = c || 'zq' WHERE (NOT (n > b)) OR (n < 44)
SELECT name, name, name FROM t1 WHERE (name IS NOT NULL) OR (NOT (id <= -42))
UPDATE t2 SET c = 'fjpf' WHERE n IS NULL
DELETE FROM t1 WHERE NOT (NOT (name IS NULL))
INSERT INTO t3 (k, s) VALUES (13, 'f')
COMMIT
BEGIN
DELETE FROM t1 WHERE id + 1 < -12
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, -50, 'l')
UPDATE t1 SET v = v % 2, name = 'ituut' WHERE NOT (v + 4 = -43)
SELECT s, k / 3, s FROM t3 WHERE NOT (NOT (k % 3 <> 2))
SELECT c FROM t2
ROLLBACK
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
INSERT INTO t3 (k) VALUES (10), (1), (20)
INSERT INTO t2 (a, b, n, c) VALUES (5, 5, -24, 'lftcp')
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 17, 'vp'), (3, 6, -44, 'kalw')
UPDATE t1 SET name = 'pd', v = v % 2 WHERE (id IS NULL) OR (id IS NOT NULL)
DELETE FROM t3 WHERE s || 'ybjnk' > 'ho'
INSERT INTO t3 (k, s) VALUES (16, 'nt')
DELETE FROM t3
SELECT s, s FROM t3 WHERE s > s
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
SELECT id + 6 AS al0, name, id FROM t1 WHERE name < name
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1 WHERE (48 <> -7) OR ((id <= id) AND (v = 30))
SELECT * FROM t1 WHERE name >= 'km'
INSERT INTO t3 (k, s) VALUES (17, 'mecbx'), (28, NULL)
SELECT s, -33 AS al1 FROM t3
UPDATE t1 SET name = 'ew' WHERE name > name
SELECT * FROM t1 WHERE name <= name
UPDATE t3 SET s = s || 'vwoo' WHERE k <> -14
INSERT INTO t1 (id, v, name) VALUES (10, NULL, 'zhm')
SELECT * FROM t1
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (26, 'yy')
UPDATE t2 SET c = c || 'l' WHERE NOT (NOT (n IS NULL))
SELECT k + 6, k FROM t3 WHERE k = -43
UPDATE t2 SET c = c || 'oz' WHERE b >= n
CREATE INDEX IF NOT EXISTS t2_n ON t2 (n)
SELECT * FROM t3 WHERE ((s = s) OR (k < -38)) OR (NOT (k < k))
DROP TABLE IF EXISTS t3
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
UPDATE t1 SET v = v - 1 WHERE v * 2 = -44
UPDATE t2 SET c = 'entrq', n = n + 3 WHERE NOT (c <= c)
ROLLBACK
UPDATE t2 SET c = c || 'flyza' WHERE ((c <= c) OR (c IS NOT NULL)) AND (b IS NOT NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
UPDATE t3 SET s = s || 'g'
SELECT k + 1 AS al0, k AS al1 FROM t3 WHERE NOT (-1 > 10)
SELECT * FROM t3 WHERE k > -41
DELETE FROM t1 WHERE id * 3 < -2
COMMIT
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t2 WHERE b = -16
UPDATE t3 SET s = s || 'bbpv'
COMMIT
BEGIN
UPDATE t2 SET c = 'jwjbl'
SELECT -2 AS al0 FROM t2
SELECT * FROM t2
UPDATE t2 SET c = c || 'd' WHERE a - 3 < -15
SELECT v % 3 AS al0 FROM t1 WHERE ((name = name) OR (v < -47)) AND (v > id)
DELETE FROM t3 WHERE NOT ((s >= s) AND (s || 'b' = 'z'))
SELECT * FROM t2
SELECT * FROM t3 WHERE k + 3 <> 46
UPDATE t2 SET n = n - 8, c = 'euggp' WHERE (c <> c) OR (a IS NULL)
UPDATE t3 SET s = s || 'nf' WHERE s >= s
ROLLBACK
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -26, NULL), (4, 1, -11, 'duqi'), (5, 0, 6, 'wudh')
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 21, 'bluzx')
SELECT s, k, s FROM t3
INSERT INTO t1 (id, v, name) VALUES (40, 38, 'mn')
UPDATE t3 SET s = s || 'af' WHERE s <= s
SELECT * FROM t2 WHERE ((n IS NULL) OR (n >= n)) OR ((c IS NOT NULL) AND (c IS NOT NULL))
DELETE FROM t1
UPDATE t2 SET c = c || 'ecq'
INSERT INTO t2 (a, b, n, c) VALUES (0, 2, -10, 'ufhb'), (4, 3, -8, 'rwh'), (0, 2, -35, 'yp')
UPDATE t1 SET name = name || 'zbkd'
SELECT s FROM t3 WHERE NOT ((s || 'f' <= 'xbsb') AND (k IS NOT NULL))
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
UPDATE t1 SET name = name || 'v', v = v + 5 WHERE 'aouu' <> 'sxjuz'
UPDATE t3 SET s = 'vgb'
SELECT k - 2 FROM t3
UPDATE t3 SET s = s || 'aelk' WHERE (('xyugy' <> 'ae') OR (k >= k)) AND (NOT (k + 5 = -26))
DELETE FROM t3 WHERE s > s
SELECT * FROM t3 WHERE (NOT (k - 7 < 29)) OR ((s <= 'gi') OR (k <> -43))
UPDATE t2 SET n = -39 WHERE -49 = -34
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t1
UPDATE t2 SET n = n % -3 WHERE ((a <= b) AND (14 >= -17)) OR ((b - 4 < 34) AND (c IS NOT NULL))
DELETE FROM t3
SELECT n FROM t2 WHERE c || 'kxzw' < 'e'
SELECT * FROM t2 WHERE c < c
INSERT INTO t2 (a, b, n, c) VALUES (4, 3, 33, 'ifkcg')
SELECT k, s, s FROM t3 WHERE (('nime' > 'ofdn') OR (k <= k)) AND (NOT (k <> 1))
SELECT * FROM t1 WHERE id <> 6
COMMIT
DELETE FROM t3 WHERE (k > k) OR (NOT (s || 'thbyy' > 'u'))
BEGIN
UPDATE t3 SET s = 'yx' WHERE NOT (NOT (k < 44))
UPDATE t3 SET s = 'qeye' WHERE k IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (0, 6, 34, 'h'), (3, 6, NULL, 'iqkho'), (5, 6, -38, 'soho')
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t3 (k) VALUES (27), (26), (4)
UPDATE t1 SET v = v + 3, name = 'bke' WHERE NOT (v IS NULL)
INSERT INTO t1 (id, v, name) VALUES (28, -48, 'bfe')
SELECT v + 4, v FROM t1 WHERE name <> name
UPDATE t2 SET n = n - 2
INSERT INTO t2 (a, b, n, c) VALUES (5, 4, -20, 'gnrr'), (2, 3, -41, NULL), (2, 2, 39, 'a')
UPDATE t2 SET n = 10, c = NULL WHERE ((a > a) OR ('qd' <> 'hf')) AND (b > 29)
UPDATE t1 SET v = v + 7 WHERE v > -9
SELECT k AS al0 FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, NULL, 'voyz')
SELECT n, 8 FROM t2 WHERE 'quik' || c <= 'byrwp'
SELECT * FROM t3
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT v FROM t1 WHERE NOT ((name = name) OR (id = -4))
COMMIT
INSERT INTO t1 (id, v, name) VALUES (20, 47, 'lxi')
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 28, NULL), (4, 0, 43, 'fdeyr')
SELECT k FROM t3 WHERE (('n' || s <> 'cvor') AND (k < 26)) AND (s IS NULL)
SELECT id, v / 2 FROM t1 WHERE (name < name) AND (NOT (id = 13))
SELECT c, a, b FROM t2 WHERE ((b <> b) AND (b <= n)) OR (a IS NOT NULL)
SELECT name FROM t1 WHERE name < name
SELECT k FROM t3 WHERE NOT (k < k)
SELECT k AS al0 FROM t3 WHERE (14 <= 23) AND (s <> s)
INSERT INTO t1 (id, v, name) VALUES (-2, -2, 'enz')
COMMIT
DELETE FROM t2
BEGIN
UPDATE t1 SET name = 'd' WHERE NOT ((name <= 'hcvsf') OR (v + 1 <= -16))
SELECT s FROM t3 WHERE (s || 'ftrob' <> 'xwh') AND ((k <> -21) OR (s < 'i'))
DELETE FROM t1 WHERE (name > name) OR ((id IS NULL) OR (v <= v))
INSERT INTO t1 (id, v, name) VALUES (7, 49, 'me'), (24, -29, NULL), (29, 21, 'v')
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, -5, 'qnx'), (0, 5, -25, 'ol')
COMMIT
UPDATE t3 SET s = 'b' WHERE NOT (s > s)
BEGIN
SELECT v % 3 AS al0, name FROM t1 WHERE v > id
UPDATE t3 SET s = 'csyx' WHERE k IS NOT NULL
COMMIT
BEGIN
INSERT INTO t1 (id, v, name) VALUES (-3, -25, 'k')
UPDATE t1 SET name = name || 'wmxfu', v = v - 2 WHERE v >= v
DROP TABLE IF EXISTS t3
INSERT INTO t2 (a, b, n, c) VALUES (3, 6, 3, 'guw')
UPDATE t2 SET c = c || 'ssy'
DELETE FROM t2 WHERE NOT (n + 4 > -41)
SELECT s FROM t3 WHERE (s IS NOT NULL) OR ((-22 <> -39) OR (s >= s))
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (6, 6, NULL, 'v')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
BEGIN
DELETE FROM t3
DELETE FROM t1 WHERE NOT (name < name)
UPDATE t2 SET c = 'o', n = n - 5
DELETE FROM t1
INSERT INTO t3 (k, s) VALUES (19, NULL)
COMMIT
BEGIN
SELECT * FROM t2 WHERE a < a
INSERT INTO t2 (a, b, n, c) VALUES (0, 4, -7, 'mii')
COMMIT
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, 18, 'xz')
SELECT * FROM t2
DELETE FROM t3
COMMIT
UPDATE t2 SET c = 'ylaa' WHERE NOT ((a + 4 <= -17) OR ('rxgrh' || c > 'o'))
INSERT INTO t3 (k) VALUES (0)
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
SELECT id, v - 3 FROM t1
UPDATE t2 SET n = n + 2, c = c || 'mlvn' WHERE b <> a
UPDATE t1 SET v = -25 WHERE NOT (name = 'sc')
SELECT * FROM t1
UPDATE t3 SET s = s || 'pfxdf' WHERE 21 <= -43
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
DELETE FROM t1
DROP TABLE IF EXISTS t3
INSERT INTO t1 (id, v, name) VALUES (17, 9, 'qmwz'), (39, -47, NULL), (19, -23, NULL)
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
INSERT INTO t3 (k, s) VALUES (15, 'pm'), (29, 'oso'), (9, 'k')
SELECT k AS al0 FROM t3 WHERE 'jdlgz' || s <= 'palti'
INSERT INTO t3 (k, s) VALUES (29, 'ynu'), (12, 'lfo'), (30, 't')
COMMIT
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
UPDATE t1 SET v = v - 8 WHERE v * 3 <= 49
SELECT * FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -12, 'ibwgy')
UPDATE t1 SET name = 'ow'
UPDATE t1 SET name = 'hiym' WHERE v + 6 < -5
SELECT a AS al0, b, c FROM t2 WHERE b = -48
COMMIT
SELECT a FROM t2 WHERE a % 7 > 31
BEGIN
DELETE FROM t3
SELECT id + 9 AS al0, id, v AS al2 FROM t1
COMMIT
BEGIN
INSERT INTO t3 (k, s) VALUES (3, 'fy'), (13, 'xjjx')
SELECT id, name FROM t1
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
SELECT * FROM t1
UPDATE t2 SET n = -34, c = c || 'pzn' WHERE c IS NOT NULL
INSERT INTO t2 (a, b, n, c) VALUES (4, 4, -44, 'bbpkf')
SELECT * FROM t1 WHERE NOT ((name || 'z' <> 'kfsv') AND (v <> id))
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (6, -23, 'ljc')
CREATE TABLE IF NOT EXISTS t1 (id BIGINT, v BIGINT CHECK (v > -40), name TEXT UNIQUE, PRIMARY KEY (id))
SELECT v, id - 8 AS al1, name FROM t1 WHERE (name < name) AND ((name || 'exqn' >= 'ahgl') OR (name <= name))
INSERT INTO t2 (a, b, n, c) VALUES (0, 3, NULL, 'vug'), (3, 1, -4, 'z')
UPDATE t1 SET name = name || 'h' WHERE v + 6 <= -18
SELECT * FROM t3 WHERE (s IS NOT NULL) AND ((k = 50) OR (s >= s))
COMMIT
SELECT k % 3 FROM t3 WHERE ((s <= s) OR (k <> k)) OR (NOT (k * 3 > 50))
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
DELETE FROM t3 WHERE NOT (s <> s)
UPDATE t1 SET name = 'krsu' WHERE ('a' || name = 'rnahe') OR ((47 <= -45) OR (name IS NULL))
INSERT INTO t3 (k, s) VALUES (0, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -47, 'gktd')
SELECT * FROM t2 WHERE c > c
SELECT c, a, c FROM t2 WHERE (b > -8) AND (43 > 14)
DELETE FROM t2
SELECT c FROM t2 WHERE c > c
INSERT INTO t3 (k, s) VALUES (19, 'eb')
INSERT INTO t2 (a, b, n, c) VALUES (1, 0, -10, NULL)
SELECT s, k, k % 7 FROM t3
UPDATE t2 SET c = 'xlpz', n = n + 4 WHERE (NOT (c IS NOT NULL)) OR (n = 47)
COMMIT
BEGIN
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
UPDATE t3 SET s = 'lyx' WHERE NOT ((k + 1 >= 7) AND (s < s))
INSERT INTO t1 (id, v, name) VALUES (-3, -5, 'f')
SELECT a, c, b FROM t2
INSERT INTO t1 (id, v, name) VALUES (-4, 33, 'yu'), (20, 39, 'ia')
UPDATE t1 SET v = v - 2, name = name || 'wl'
SELECT s, k, k FROM t3 WHERE (k - 6 <= -9) AND (k > 17)
SELECT s, k % 7 FROM t3
SELECT k AS al0, k FROM t3 WHERE ((s IS NULL) AND (s <= s)) AND (NOT (k <= k))
INSERT INTO t1 (id, v, name) VALUES (10, 44, 'psntl'), (-1, -11, 'pkiz')
UPDATE t1 SET v = -9, name = 'lnj' WHERE NOT ((v IS NULL) AND (name < 'xqb'))
DELETE FROM t1
COMMIT
BEGIN
DROP TABLE t1
SELECT k - 5 AS al0, k FROM t3
DELETE FROM t3 WHERE NOT ((k + 5 >= -24) AND (k IS NOT NULL))
DELETE FROM t1 WHERE (-42 >= -39) OR ((v + 7 > 7) OR (v * 2 < 10))
SELECT name, 32 AS al1 FROM t1 WHERE NOT (v <= id)
COMMIT
INSERT INTO t2 (a, b, n, c) VALUES (2, 2, -48, 'fdv'), (3, 5, -23, 'kxnw'), (5, 3, -38, 'j')
SELECT a, b, a AS al2 FROM t2 WHERE 'aogu' || c >= 'hjuu'
CREATE TABLE IF NOT EXISTS t2 (a BIGINT, b BIGINT, n BIGINT, c TEXT, PRIMARY KEY (a, b), CHECK (n IS NULL OR n <> 13))
BEGIN
SELECT b - 7 AS al0 FROM t2 WHERE NOT ((c < c) AND (c <> 'n'))
SELECT v + 1 FROM t1 WHERE (id > 48) AND ((-29 > 43) AND (id - 9 < 27))
INSERT INTO t3 (k, s) VALUES (14, 'bx')
UPDATE t3 SET s = 'kk'
UPDATE t1 SET name = 'l'
DROP TABLE IF EXISTS t2
INSERT INTO t3 (k, s) VALUES (8, 'f'), (3, 'pt'), (15, 'pwt')
ROLLBACK
BEGIN
INSERT INTO t3 (k, s) VALUES (6, 'otbw')
ROLLBACK
BEGIN
INSERT INTO t1 (id, v, name) VALUES (18, 5, NULL)
SELECT * FROM t2 WHERE c >= c
UPDATE t1 SET v = -26 WHERE NOT ((name = 'f') OR (name > name))
ROLLBACK
BEGIN
SELECT s FROM t3
INSERT INTO t2 (a, b, n, c) VALUES (5, 6, -1, 'tx')
INSERT INTO t2 (a, b, n, c) VALUES (1, 5, 21, NULL), (5, 3, -28, 'pcu')
INSERT INTO t1 (id, v, name) VALUES (37, -38, 'wkc'), (40, -43, NULL), (22, NULL, 'xyi')
SELECT * FROM t3
DELETE FROM t1
SELECT a + 2 AS al0, a, -17 AS al2 FROM t2
INSERT INTO t2 (a, b, n, c) VALUES (1, 1, -3, NULL), (4, 3, 27, 'xsblp'), (1, 5, 1, NULL)
INSERT INTO t2 (a, b, n, c) VALUES (1, 6, 22, 'pqwc')
INSERT INTO t2 (a, b, n, c) VALUES (5, 2, -40, 'a')
ROLLBACK
UPDATE t2 SET n = n + 3
BEGIN
SELECT id, id, v % 2 AS al2 FROM t1
DROP TABLE IF EXISTS t2
SELECT c FROM t2
COMMIT
DELETE FROM t1 WHERE name < name
BEGIN
DELETE FROM t1 WHERE v = id
INSERT INTO t3 (k) VALUES (27)
UPDATE t2 SET n = n - 7, c = c || 'deb'
SELECT c, n FROM t2 WHERE NOT (b IS NOT NULL)
INSERT INTO t2 (a, b, n, c) VALUES (4, 5, -35, 'dtrny')
SELECT * FROM t3 WHERE k IS NOT NULL
SELECT v AS al0, id / 2 AS al1 FROM t1
INSERT INTO t2 (a, b, n, c) VALUES (2, 3, NULL, 'ot')
UPDATE t2 SET n = n - 9, c = 'p'
INSERT INTO t1 (id, v, name) VALUES (0, 47, 'zz'), (10, NULL, 'vtap'), (31, 39, NULL)
SELECT v - 4 AS al0, v, v FROM t1 WHERE (v > id) OR (v < -31)
SELECT v AS al0, name, v - 6 AS al2 FROM t1
COMMIT
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
INSERT INTO t2 (a, b, n, c) VALUES (2, 4, NULL, 'pj'), (2, 4, -2, 'sy')
INSERT INTO t3 (k) VALUES (26), (19), (17)
ROLLBACK
CREATE TABLE IF NOT EXISTS t3 (k BIGINT, s TEXT NOT NULL DEFAULT 'x', PRIMARY KEY (k))
BEGIN
