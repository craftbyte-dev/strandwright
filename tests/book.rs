use strandwright::book;
use strandwright::construction::Kind;
use strandwright::design::Hardness;
use strandwright::splice;
use strandwright::tar::Level;
use strandwright::units::System;

const BOOK: &str = r#"
[ropery]
name = "Test Ropery"
walk = "300 m"
units = "imperial"
crew = 4
wage = 18.5
start = "2025-05-05"

[[stock]]
fibre = "manila"
held = "800 kg"
price = 4.2

[[order]]
id = "A101"
customer = "Harbour Trust"
fibre = "manila"
size = "24 mm"
length = "220 m"
count = 2
ends = ["eye", "back"]
eye = "300 mm"
due = "2025-05-20"
load = "5 kN"
use = "lifting"

[[order]]
id = "A102"
customer = "Mill Museum"
fibre = "hemp"
size = "3 in circ"
kind = "shroud"
hardness = "hard"
length = "50 fathom"
tarred = "half"
"#;

#[test]
fn a_book_reads_in_full() {
    let b = book::parse(BOOK).unwrap();
    assert_eq!(b.ropery.name, "Test Ropery");
    assert_eq!(b.ropery.walk.length, 300.0);
    assert_eq!(b.ropery.system, System::Imperial);
    assert_eq!(b.ropery.crew, 4);
    assert_eq!(b.ropery.start.unwrap().to_string(), "2025-05-05");
    assert_eq!(b.stock.len(), 1);
    assert_eq!(b.stock[0].held, 800.0);
    let a = b.order("A101").unwrap();
    assert_eq!(a.count, 2);
    assert_eq!(a.ends, vec![splice::Kind::Eye, splice::Kind::Back]);
    assert_eq!(a.eye, Some(0.3));
    assert_eq!(a.load, Some(5000.0));
    assert_eq!(a.use_.unwrap().name, "lifting");
    let h = b.order("A102").unwrap();
    assert_eq!(h.spec.construction.kind, Kind::Shroud);
    assert_eq!(h.spec.hardness, Hardness::Hard);
    assert_eq!(h.tar, Some(Level::Half));
    assert!((h.length - 50.0 * 1.8288).abs() < 1e-9);
    assert!(b.order("Z9").is_err());
    assert!(b.stock_of(h.spec.fibre).is_none());
}

#[test]
fn defaults_fill_what_is_left_out() {
    let b = book::parse("[ropery]\nname = \"R\"\nwalk = \"200 m\"\n").unwrap();
    assert_eq!(b.ropery.forming, 60.0);
    assert_eq!(b.ropery.laying, 40.0);
    assert_eq!(b.ropery.hours, 8.0);
    assert_eq!(b.ropery.currency, "GBP");
    assert!(b.orders.is_empty() && b.stock.is_empty());
}

fn refused(text: &str, needle: &str) {
    match book::parse(text) {
        Err(e) => assert!(e.to_string().contains(needle), "{e}"),
        Ok(_) => panic!("accepted:\n{text}"),
    }
}

const HEAD: &str = "[ropery]\nname = \"R\"\nwalk = \"200 m\"\n";

#[test]
fn bad_books_are_refused_with_the_order_named() {
    refused(
        "[ropery]\nname = \"R\"\nwalk = \"200 m\"\ncolour = \"red\"\n",
        "unknown field",
    );
    refused(&format!("{HEAD}[[order]]\nid = \"B1\"\ncustomer = \"c\"\nfibre = \"silk\"\nsize = \"10 mm\"\nlength = \"10 m\"\n"), "order B1");
    refused(&format!("{HEAD}[[order]]\nid = \"B2\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"10 m\"\nends = [\"eye\"]\n"), "eye's size");
    refused(&format!("{HEAD}[[order]]\nid = \"B3\"\ncustomer = \"c\"\nfibre = \"nylon\"\nsize = \"10 mm\"\nlength = \"10 m\"\ntarred = \"full\"\n"), "tar is for natural fibre");
    refused(&format!("{HEAD}[[order]]\nid = \"B4\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"10 m\"\ncount = 0\n"), "no ropes");
    refused(&format!("{HEAD}[[order]]\nid = \"B5\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"10 m\"\n[[order]]\nid = \"B5\"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"10 m\"\n"), "twice");
    refused(&format!("{HEAD}[[stock]]\nfibre = \"hemp\"\nheld = \"1 kg\"\nprice = 1.0\n[[stock]]\nfibre = \"hemp\"\nheld = \"1 kg\"\nprice = 1.0\n"), "stocked twice");
    refused("[ropery]\nname = \"R\"\nwalk = \"0 m\"\n", "the walk");
    refused(
        "[ropery]\nname = \"R\"\nwalk = \"200 m\"\nhours = 30.0\n",
        "working day",
    );
    refused(
        "[ropery]\nname = \"R\"\nwalk = \"200 m\"\nmargin = 2.0\n",
        "margin",
    );
    refused("not toml at all [", "not an order book");
    refused(&format!("{HEAD}[[order]]\nid = \" \"\ncustomer = \"c\"\nfibre = \"hemp\"\nsize = \"10 mm\"\nlength = \"10 m\"\n"), "no id");
}

#[test]
fn reading_a_missing_file_names_it() {
    let e = book::read(std::path::Path::new("no/such/book.toml")).unwrap_err();
    assert!(e.to_string().contains("book.toml"), "{e}");
}

#[test]
fn a_ropery_can_define_its_own_fibre() {
    let text = format!(
        "{HEAD}[[fibre]]\nname = \"Tested Hemp\"\nlike = \"hemp\"\ntenacity = \"40 cN/tex\"\nelongation = \"2.5%\"\nguide = 64.0\nnote = \"our own retted hemp, tested 2025\"\n\
         [[stock]]\nfibre = \"tested hemp\"\nheld = \"200 kg\"\nprice = 7.0\n\
         [[order]]\nid = \"T1\"\ncustomer = \"c\"\nfibre = \"Tested Hemp\"\nsize = \"20 mm\"\nlength = \"30 m\"\n"
    );
    let b = book::parse(&text).unwrap();
    let f = b.fibres[0];
    assert_eq!(f.name, "tested hemp");
    assert!((f.tenacity - 0.40).abs() < 1e-12);
    assert!((f.elongation - 0.025).abs() < 1e-12);
    assert_eq!(f.guide, 64.0);
    assert!(f.note.contains("retted"));
    assert_eq!(b.orders[0].spec.fibre.name, "tested hemp");
    assert_eq!(b.stock[0].fibre.name, "tested hemp");
    let hemp = strandwright::fibre::named("hemp").unwrap();
    assert_eq!(f.density, hemp.density);
    let d = b.orders[0].design().unwrap();
    assert!(
        strandwright::strength::breaking_force(&d.rope)
            .unwrap()
            .force
            > 0.0
    );
}

#[test]
fn own_fibres_are_checked() {
    refused(
        &format!("{HEAD}[[fibre]]\nname = \"hemp\"\nlike = \"sisal\"\n"),
        "already has",
    );
    refused(
        &format!("{HEAD}[[fibre]]\nname = \"x\"\nlike = \"silk\"\n"),
        "fibre x",
    );
    refused(
        &format!("{HEAD}[[fibre]]\nname = \"x\"\nlike = \"hemp\"\nelongation = \"3\"\n"),
        "percentage",
    );
    refused(
        &format!("{HEAD}[[fibre]]\nname = \"x\"\nlike = \"hemp\"\nguide = -1.0\n"),
        "guide",
    );
    refused(&format!("{HEAD}[[fibre]]\nname = \"x\"\nlike = \"hemp\"\n[[fibre]]\nname = \"x\"\nlike = \"jute\"\n"), "defined twice");
}
