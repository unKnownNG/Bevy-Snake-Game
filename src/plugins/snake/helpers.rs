pub fn wrap_counter(base: u32, delta: i32, limit: u32) -> u32 {
    let result = (base as i32 + delta).rem_euclid(limit as i32);
    return result as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_counter_wraps_forward() {
        assert_eq!(wrap_counter(0, 1, 5), 1);
        assert_eq!(wrap_counter(4, 1, 5), 0);
    }

    #[test]
    fn wrap_counter_wraps_backward() {
        assert_eq!(wrap_counter(0, -1, 5), 4);
        assert_eq!(wrap_counter(2, -3, 5), 4);
    }

    #[test]
    fn wrap_counter_handles_large_deltas() {
        assert_eq!(wrap_counter(1, 7, 5), 3);
        assert_eq!(wrap_counter(3, -9, 5), 4);
    }
}