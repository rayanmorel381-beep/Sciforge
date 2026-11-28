//! Find the probability that two independently sampled alleles differ at a two-allele locus.

use sciforge_lib::biology::genomics::variants::heterozygosity;

fn main() {
    let result = heterozygosity(&[0.25, 0.75]);
    let expected: f64 = 0.375;
    println!("{result} probability");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
