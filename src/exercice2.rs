/// Implémente le crible d'Eratosthène.
/// La fonction retourne un vecteur contenant les nombres premiers inférieurs ou égaux à `n`.
///
/// # Exemple
/// ```
/// let r = td_exercices_choisis::exercice2::sieve(7);
/// assert_eq!(r, vec![2, 3, 5, 7])
/// ```
pub fn sieve(n: u32) -> Vec<u32> {
    if n < 2 {
        return Vec::new();
    }

    let mut nb_premiers: Vec<u32> = Vec::new();
    nb_premiers.push(2);
    for i in 2..(n + 1) {
        for nb in &nb_premiers {
            if i % nb == 0 {
                break;
            } else if nb * nb > i {
                nb_premiers.push(i);
                break;
            }
            }
        }
    nb_premiers
    }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn n_zero() {
        let m = sieve(0);
        assert_eq!(m.len(), 0);
    }

    #[test]
    fn n_thirty() {
        let m = sieve(30);
        assert_eq!(m, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }
}
