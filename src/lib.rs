pub fn sapa(nama: &str) -> String {
    format!("Halo, {}! apa kabar?", nama)
}

pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sapa() {
        assert_eq!(sapa("Budi"), "Halo, Budi! apa kabar?");
    }

    #[test]
    fn test_tambah() {
        assert_eq!(tambah(2, 2), 4);
    }
}
