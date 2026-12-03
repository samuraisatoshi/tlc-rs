//! A estatística do grau de saída do grafo de estados: para cada estado expandido, quantos sucessores novos ele trouxe.
//!
//! Derivado de `tlc2/util/statistics/FixedSizedBucketStatistics.java` e `AbstractBucketStatistics.java` (o `Worker` guarda uma por thread, com 32 baldes) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

/// Os baldes do `Worker`: o grau de saída máximo "parece suficiente" em 32, e o último balde
/// recolhe tudo o que passa disso.
const BUCKETS: usize = 32;

#[derive(Debug, Clone)]
pub struct OutDegree {
    buckets: [u64; BUCKETS],
    observations: u64,
}

impl Default for OutDegree {
    fn default() -> Self {
        OutDegree::new()
    }
}

impl OutDegree {
    pub fn new() -> OutDegree {
        OutDegree {
            buckets: [0; BUCKETS],
            observations: 0,
        }
    }

    /// `addSample(amount)`: o balde `amount`, ou o último se passar do limite.
    pub fn add_sample(&mut self, amount: usize) {
        self.buckets[amount.min(BUCKETS - 1)] += 1;
        self.observations += 1;
    }

    pub fn observations(&self) -> u64 {
        self.observations
    }

    /// Junta as amostras de outra estatística: cada thread da busca em paralelo conta nos próprios
    /// baldes e o resultado do fim soma todos.
    pub fn merge(&mut self, other: &OutDegree) {
        for (degree, count) in other.samples() {
            self.buckets[degree] += count;
        }
        self.observations += other.observations;
    }

    /// Os baldes com amostras, em ordem de grau (`getSamples()`).
    fn samples(&self) -> impl Iterator<Item = (usize, u64)> + '_ {
        self.buckets
            .iter()
            .enumerate()
            .filter(|(_, count)| **count > 0)
            .map(|(degree, count)| (degree, *count))
    }

    /// `getMin()`: o menor grau visto, ou -1 sem amostras.
    pub fn min(&self) -> i64 {
        self.samples()
            .next()
            .map_or(-1, |(degree, _)| degree as i64)
    }

    /// `getMax()`: o maior grau visto, ou -1 sem amostras.
    pub fn max(&self) -> i64 {
        self.samples()
            .last()
            .map_or(-1, |(degree, _)| degree as i64)
    }

    /// `getMean()`: a soma dos graus sobre as observações, ou -1 sem amostras.
    pub fn mean(&self) -> f64 {
        if self.observations == 0 {
            return -1.0;
        }
        let sum: u64 = self
            .samples()
            .map(|(degree, count)| count * degree as u64)
            .sum();
        sum as f64 / self.observations as f64
    }

    /// `getPercentile(quantile)`: o grau do balde em que a posição `observações * quantil` cai.
    pub fn percentile(&self, quantile: f64) -> f64 {
        if self.observations == 0 {
            return -1.0;
        }
        let quantile = quantile.clamp(0.0, 1.0);
        let position = (self.observations as f64 * quantile) as u64;
        let mut seen = 0;
        for (degree, count) in self.samples() {
            seen += count;
            if seen > position {
                return degree as f64;
            }
        }
        quantile
    }

    /// Os quatro números da mensagem `TLC_STATE_GRAPH_OUTDEGREE`, na ordem dos parâmetros dela:
    /// mínimo, média arredondada, percentil 95 arredondado e máximo.
    pub fn message_parameters(&self) -> [String; 4] {
        [
            self.min().to_string(),
            java_round(self.mean()).to_string(),
            java_round(self.percentile(0.95)).to_string(),
            self.max().to_string(),
        ]
    }
}

/// `Math.round(double)`: o inteiro mais próximo, com a metade arredondada para cima.
fn java_round(value: f64) -> i64 {
    (value + 0.5).floor() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(samples: &[usize]) -> OutDegree {
        let mut stats = OutDegree::new();
        for sample in samples {
            stats.add_sample(*sample);
        }
        stats
    }

    #[test]
    fn without_samples_everything_is_minus_one() {
        let stats = OutDegree::new();
        assert_eq!(stats.observations(), 0);
        assert_eq!((stats.min(), stats.max()), (-1, -1));
        assert_eq!(stats.mean(), -1.0);
        assert_eq!(stats.percentile(0.95), -1.0);
    }

    #[test]
    fn the_diamond_graph_has_outdegrees_one_two_one_zero() {
        // Diamond: o jar escreveu "average outdegree 1 (minimum 0, maximum 2, 95th percentile 2)".
        let stats = with(&[2, 1, 1, 0]);
        assert_eq!(
            stats.message_parameters(),
            ["0", "1", "2", "2"].map(String::from)
        );
        assert_eq!(stats.mean(), 1.0);
    }

    #[test]
    fn the_mean_rounds_half_up_and_the_overflow_bucket_collects_the_large_degrees() {
        assert_eq!(
            with(&[1, 2]).message_parameters()[1],
            "2",
            "1,5 arredonda para 2"
        );
        let stats = with(&[0, 40, 100]);
        assert_eq!(stats.max(), 31, "o último balde é o 31");
        assert_eq!(stats.min(), 0);
    }

    #[test]
    fn merging_two_local_tallies_gives_the_same_numbers_as_one_tally() {
        let mut whole = with(&[2, 1, 1, 0]);
        let mut left = with(&[2, 1]);
        left.merge(&with(&[1, 0]));
        whole.merge(&OutDegree::new());
        assert_eq!(left.message_parameters(), whole.message_parameters());
        assert_eq!(left.observations(), 4);
    }

    #[test]
    fn the_percentile_is_the_degree_of_the_bucket_where_the_position_falls() {
        let stats = with(&[0, 0, 0, 1, 1, 1, 1, 1, 1, 5]);
        assert_eq!(stats.percentile(0.5), 1.0);
        assert_eq!(stats.percentile(0.95), 5.0);
        assert_eq!(stats.percentile(0.0), 0.0);
        // O quantil passa de 1 e é cortado em 1: a posição é a das observações e nenhum balde a
        // passa, então o jar devolve o próprio quantil (uma peculiaridade do original).
        assert_eq!(stats.percentile(2.0), 1.0);
    }
}
