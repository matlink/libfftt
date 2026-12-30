use serde::Deserialize;
use std::ops::Add;

use crate::journee::Journee;

#[derive(Clone, Default, Debug, Deserialize)]
/// une partie représente l'ensemble des rencontres d'une saison
pub struct Partie {
    /// le nombre de matchs validés
    #[allow(dead_code)]
    processed: u8,
    /// le nombre total de matchs effectués
    num_matchs: u8,
    /// les points gagnés sur ces matchs
    ex: f32,
    /// les rencontres
    pub journees: Vec<Journee>,
}

/// la somme de 2 parties
impl Add for Partie {
    type Output = Partie;
    fn add(self, other: Partie) -> Self {
        Partie {
            num_matchs: self.num_matchs + other.num_matchs,
            ex: self.ex + other.ex,
            journees: self.journees.into_iter().chain(other.journees).collect(),
            ..self
        }
    }
}

impl Partie {
    /// la somme d'un ensemble de parties
    pub fn sum_parties(parties: &[Partie]) -> Partie {
        parties.iter().fold(Partie::default(), |x, y| x + y.clone())
    }

    /// regroupe les journées d'une partie
    pub fn regrouper_journees(mut self) -> Partie {
        self.journees.sort();
        let mut journees: Vec<Journee> = Vec::new();
        for j in &self.journees {
            match journees.last() {
                Some(last) if last.date == j.date => {
                    if let Some(autre_journee) = journees.pop() {
                        journees.push(autre_journee + j.clone());
                    }
                }
                _ => journees.push(j.clone()),
            }
        }
        self.journees = journees;
        self
    }
}
