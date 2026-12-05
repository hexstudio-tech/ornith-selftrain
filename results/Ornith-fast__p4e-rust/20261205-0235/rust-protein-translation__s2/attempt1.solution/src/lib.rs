pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for codon in rna.chunks(3) {
        match codon {
            "AUG" => proteins.push("Methionine"),
            "UUU" | "UUC" => proteins.push("Phenylalanine"),
            "UUA" | "UUG" => proteins.push("Leucine"),
            "UCU" | "UCC" | "UCA" | "UCG" => proteins.push("Serine"),
            "UAU" | "UAC" => proteins.push("Tyrosine"),
            "UGU" | "UGC" => proteins.push("Cysteine"),
            "UGG" => proteins.push("Tryptophan"),
            "UAA" | "UAG" | "UGA" => return Some(proteins),
            _ => return None,
        }
    }

    Some(proteins)
}
