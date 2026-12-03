//! A fixture de `CD-TLARS-090`: um `Value` atravessa threads.
//!
//! N threads só podem compartilhar um estado se o valor for `Send + Sync`. Antes da conversão
//! (`Rc` e `RefCell`) este arquivo não compilava.

/// Um `Value` pode ir para outra thread e ser lido por várias ao mesmo tempo.
#[test]
fn value_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<tla_value::Value>();
}
