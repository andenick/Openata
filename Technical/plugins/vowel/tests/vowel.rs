use ct_test::*;
use ct_vowel::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
