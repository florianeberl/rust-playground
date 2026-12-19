fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    #[test]
    fn true_is_true() {
        assert_eq!(true, true);
    }
}
