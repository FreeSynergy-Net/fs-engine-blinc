//! The sample data of the first window: the description of a people list (one table) and thirty people. SAMPLE DATA, no host.
//!
//! Pattern: Test fixture builder (the description and the records the module would give).

/// The description of the frontend: one window with a table over the people source, four columns.
pub const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "people-list"
extends = "net.freesynergy.People"
title = "people-title"

[[source]]
elem = "source:1"
n = 1
contract = "people@>=0.0.1, <0.2.0"
type = "Person"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:people"
at = "grid"
block = "grid"
source = 1
title = "people-title"
set = { grid = "people" }

[[page.place.bind]]
elem = "bind:people/1"
slot = "cells"
nth = 0
field = "name"
role = "display"

[[page.place.bind]]
elem = "bind:people/2"
slot = "cells"
nth = 1
field = "mail"
role = "display"

[[page.place.bind]]
elem = "bind:people/3"
slot = "cells"
nth = 2
field = "city"
role = "display"

[[page.place.bind]]
elem = "bind:people/4"
slot = "cells"
nth = 3
field = "phone"
role = "display"

[[message]]
elem = "message:people-title"
key = "people-title"
lang = "en"
text = "People"
"#;

/// The records the (fake) people module gives.
pub const RECORDS: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0001"
name = "Ada Lovelace"
mail = "ada.lovelace@example.org"
city = "Berlin"
phone = "+49 30 5550 1000"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0002"
name = "Ben Carter"
mail = "ben.carter@example.org"
city = "Lisbon"
phone = "+49 30 5550 1007"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0003"
name = "Chen Wei"
mail = "chen.wei@example.org"
city = "Oslo"
phone = "+49 30 5550 1014"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0004"
name = "Dara Okafor"
mail = "dara.okafor@example.org"
city = "Lagos"
phone = "+49 30 5550 1021"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0005"
name = "Elif Demir"
mail = "elif.demir@example.org"
city = "Izmir"
phone = "+49 30 5550 1028"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0006"
name = "Femi Adeyemi"
mail = "femi.adeyemi@example.org"
city = "Prague"
phone = "+49 30 5550 1035"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0007"
name = "Greta Lind"
mail = "greta.lind@example.org"
city = "Madrid"
phone = "+49 30 5550 1042"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0008"
name = "Hugo Marin"
mail = "hugo.marin@example.org"
city = "Turin"
phone = "+49 30 5550 1049"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0009"
name = "Ines Duarte"
mail = "ines.duarte@example.org"
city = "Berlin"
phone = "+49 30 5550 1056"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000a"
name = "Jonas Weber"
mail = "jonas.weber@example.org"
city = "Lisbon"
phone = "+49 30 5550 1063"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000b"
name = "Kira Novak"
mail = "kira.novak@example.org"
city = "Oslo"
phone = "+49 30 5550 1070"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000c"
name = "Luca Bianchi"
mail = "luca.bianchi@example.org"
city = "Lagos"
phone = "+49 30 5550 1077"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000d"
name = "Mara Ionescu"
mail = "mara.ionescu@example.org"
city = "Izmir"
phone = "+49 30 5550 1084"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000e"
name = "Nils Berg"
mail = "nils.berg@example.org"
city = "Prague"
phone = "+49 30 5550 1091"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b000f"
name = "Olga Petrova"
mail = "olga.petrova@example.org"
city = "Madrid"
phone = "+49 30 5550 1098"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0010"
name = "Pavel Horak"
mail = "pavel.horak@example.org"
city = "Turin"
phone = "+49 30 5550 1105"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0011"
name = "Quinn Murphy"
mail = "quinn.murphy@example.org"
city = "Berlin"
phone = "+49 30 5550 1112"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0012"
name = "Rosa Alvarez"
mail = "rosa.alvarez@example.org"
city = "Lisbon"
phone = "+49 30 5550 1119"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0013"
name = "Sven Larsen"
mail = "sven.larsen@example.org"
city = "Oslo"
phone = "+49 30 5550 1126"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0014"
name = "Tara Singh"
mail = "tara.singh@example.org"
city = "Lagos"
phone = "+49 30 5550 1133"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0015"
name = "Uma Rao"
mail = "uma.rao@example.org"
city = "Izmir"
phone = "+49 30 5550 1140"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0016"
name = "Vera Kovacs"
mail = "vera.kovacs@example.org"
city = "Prague"
phone = "+49 30 5550 1147"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0017"
name = "Wim de Vries"
mail = "wim.de.vries@example.org"
city = "Madrid"
phone = "+49 30 5550 1154"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0018"
name = "Xena Papas"
mail = "xena.papas@example.org"
city = "Turin"
phone = "+49 30 5550 1161"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b0019"
name = "Yusuf Aydin"
mail = "yusuf.aydin@example.org"
city = "Berlin"
phone = "+49 30 5550 1168"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b001a"
name = "Zoe Laurent"
mail = "zoe.laurent@example.org"
city = "Lisbon"
phone = "+49 30 5550 1175"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b001b"
name = "Anton Reiter"
mail = "anton.reiter@example.org"
city = "Oslo"
phone = "+49 30 5550 1182"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b001c"
name = "Bea Santos"
mail = "bea.santos@example.org"
city = "Lagos"
phone = "+49 30 5550 1189"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b001d"
name = "Cyrus Vale"
mail = "cyrus.vale@example.org"
city = "Izmir"
phone = "+49 30 5550 1196"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-0000000b001e"
name = "Dina Haddad"
mail = "dina.haddad@example.org"
city = "Prague"
phone = "+49 30 5550 1203"
"#;
