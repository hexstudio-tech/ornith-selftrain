pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for chunk in rna.as_bytes().chunks(3) {
        let codon: &[u8; 3] = match chunk.try_into() {
            Ok(c) => c,
            Err(_) => return None, // incomplete codon at the end
        };

        match codon {
            b"AUG" => proteins.push("Methionine"),
            b"UUU" | b"UUC" => proteins.push("Phenylalanine"),
            b"UUA" | b"UUG" => proteins.push("Leucine"),
            b"UCU" | b"UCC" | b"UCA" | b"UCG" => proteins.push("Serine"),
            b"UAU" | b"UAC" => proteins.push("Tyrosine"),
            b"UGU" | b"UGC" => proteins.push("Cysteine"),
            b"UGG" => proteins.push("Tryptophan"),
            b"UAA" | b"UAG" | b"UGA" => return Some(proteins),
            _ => return None, // unknown codon
        }
    }

    Some(proteins)
}
