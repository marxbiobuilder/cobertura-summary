use roxmltree::{Document, Node, ParsingOptions};
use std::{env, error::Error, fs};

fn attribute<'a>(element: Node<'a, '_>, name: &str) -> Result<&'a str, String> {
    element
        .attribute(name)
        .ok_or_else(|| format!("Missing {name} on <{}>", element.tag_name().name()))
}

fn rating(line_rate: f64) -> (&'static str, &'static str) {
    if line_rate < 0.60 {
        ("❌", "critical")
    } else if line_rate < 0.80 {
        ("➖", "yellow")
    } else {
        ("✔", "success")
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .ok_or("Usage: cobertura-summary <coverage.xml>")?;
    if args.next().is_some() {
        return Err("Usage: cobertura-summary <coverage.xml>".into());
    }
    if path == "--help" || path == "-h" {
        println!("Usage: cobertura-summary <coverage.xml>");
        println!("Render a Cobertura XML report as Markdown on standard output.");
        return Ok(());
    }
    if path == "--version" || path == "-V" {
        println!("cobertura-summary {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let xml = fs::read_to_string(path)?;
    // Cobertura reports may declare a DOCTYPE. The default resolver leaves external entities unloaded.
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(&xml, options)?;
    let coverage = document.root_element();
    if !coverage.has_tag_name("coverage") {
        return Err("Expected a Cobertura <coverage> root element".into());
    }

    let line_rate: f64 = attribute(coverage, "line-rate")?.parse()?;
    let branch_rate: f64 = attribute(coverage, "branch-rate")?.parse()?;
    let lines_covered: u64 = attribute(coverage, "lines-covered")?.parse()?;
    let lines_valid: u64 = attribute(coverage, "lines-valid")?.parse()?;
    let branches_covered: u64 = attribute(coverage, "branches-covered")?.parse()?;
    let branches_valid: u64 = attribute(coverage, "branches-valid")?.parse()?;
    let show_branches = branch_rate != 0.0 || branches_covered != 0 || branches_valid != 0;
    let (indicator, color) = rating(line_rate);

    println!(
        "![Code Coverage](https://img.shields.io/badge/Code%20Coverage-{:.0}%25-{color}?style=flat)\n",
        line_rate * 100.0
    );
    if show_branches {
        println!("Package | Line Rate | Branch Rate | Health");
        println!("-------- | --------- | ----------- | ------");
    } else {
        println!("Package | Line Rate | Health");
        println!("-------- | --------- | ------");
    }

    for package in coverage
        .children()
        .filter(|node| node.has_tag_name("packages"))
        .flat_map(|node| node.children())
        .filter(|node| node.has_tag_name("package"))
    {
        let name = attribute(package, "name")?.replace('|', r"\|");
        let line: f64 = attribute(package, "line-rate")?.parse()?;
        let (health, _) = rating(line);
        print!("{name} | {:.0}%", line * 100.0);
        if show_branches {
            let branch: f64 = attribute(package, "branch-rate")?.parse()?;
            print!(" | {:.0}%", branch * 100.0);
        }
        println!(" | {health}");
    }

    print!(
        "**Summary** | **{:.0}%** ({lines_covered} / {lines_valid})",
        line_rate * 100.0
    );
    if show_branches {
        print!(
            " | **{:.0}%** ({branches_covered} / {branches_valid})",
            branch_rate * 100.0
        );
    }
    println!(" | {indicator}");
    Ok(())
}
