pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for chunk in rna.as_bytes().chunks(3) {
        let codon = std::str::from_utf8(chunk).ok()?;

        let protein = match codon {
            "AUG" => "Methionine",
            "UUU" | "UUC" => "Phenylalanine",
            "UUA" | "UUG" => "Leucine",
            "UCU" | "UCC" | "UCA" | "UCG" => "Serine",
            "UAU" | "UAC" => "Tyrosine",
            "UGU" | "UGC" => "Cysteine",
            "UGG" => "Tryptophan",
            "UAA" | "UAG" | "UGA" => return Some(proteins),
            _ => return None,
        };

        proteins.push(protein);
    }

    Some(proteins)
}
