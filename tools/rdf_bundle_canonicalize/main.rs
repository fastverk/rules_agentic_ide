use std::error::Error;
use std::io::{self, BufWriter, Write};

use oxrdf::dataset::{CanonicalizationAlgorithm, CanonicalizationHashAlgorithm};
use oxrdf::Graph;
use oxttl::NTriplesParser;

fn main() -> Result<(), Box<dyn Error>> {
    let mut graph = Graph::new();
    for triple in NTriplesParser::new().for_reader(io::stdin().lock()) {
        graph.insert(&triple?);
    }
    graph.canonicalize(CanonicalizationAlgorithm::Rdfc10 {
        hash_algorithm: CanonicalizationHashAlgorithm::Sha256,
    });

    let mut lines: Vec<_> = graph.iter().map(|triple| triple.to_string()).collect();
    lines.sort_unstable();
    let mut output = BufWriter::new(io::stdout().lock());
    for line in lines {
        writeln!(output, "{line} .")?;
    }
    output.flush()?;
    Ok(())
}
