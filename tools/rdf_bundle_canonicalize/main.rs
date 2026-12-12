use std::error::Error;
use std::io::{self, BufWriter, Read, Write};

use oxrdf::dataset::{CanonicalizationAlgorithm, CanonicalizationHashAlgorithm};
use oxrdf::Graph;
use oxttl::NTriplesParser;

fn main() -> Result<(), Box<dyn Error>> {
    canonicalize(io::stdin().lock(), BufWriter::new(io::stdout().lock()))
}

fn canonicalize(input: impl Read, mut output: impl Write) -> Result<(), Box<dyn Error>> {
    let mut graph = Graph::new();
    for triple in NTriplesParser::new().for_reader(input) {
        graph.insert(&triple?);
    }
    graph.canonicalize(CanonicalizationAlgorithm::Rdfc10 {
        hash_algorithm: CanonicalizationHashAlgorithm::Sha256,
    });

    let mut lines: Vec<_> = graph.iter().map(|triple| triple.to_string()).collect();
    lines.sort_unstable();
    for line in lines {
        writeln!(output, "{line} .")?;
    }
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(input: &str) -> Vec<u8> {
        let mut bytes = Vec::new();
        canonicalize(input.as_bytes(), &mut bytes).unwrap();
        bytes
    }

    #[test]
    fn bundle_bytes_depend_on_graph_content() {
        let original = "_:x <urn:p> <urn:o> .\n_:x <urn:q> <urn:r> .\n";
        let reordered = "_:y <urn:q> <urn:r> .\n_:y <urn:p> <urn:o> .\n";
        let different = "_:y <urn:q> <urn:s> .\n_:y <urn:p> <urn:o> .\n";

        let canonical = render(original);
        assert_eq!(canonical, render(reordered));
        assert_eq!(canonical, render(std::str::from_utf8(&canonical).unwrap()));
        assert_ne!(canonical, render(different));
    }
}
