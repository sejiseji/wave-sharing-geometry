# Final audit hash reconciliation
First independent peer snapshot vs final local Codex audit snapshot. Old values kept as historical evidence; final SHA-256 relative paths below. The auto Rust difference is explanatory comment only. Bridge Lean finished after earlier peer hash; final 19 declarations were machine-checked and final static review covered current source. All independent tests are rerun in the final bundle.
path | peer historical SHA256 | final audited SHA256
bridge/src/lib.rs | 59b7705252edd7adbe3cacc5d4c3abca0c853a05bd54d05c49db05ccf2c59327 | 59b7705252edd7adbe3cacc5d4c3abca0c853a05bd54d05c49db05ccf2c59327
guarded-rolling/src/lib.rs | 79ac4ee9bcbce7470867b38a084a4f3a293932815a4f873ab45e707e1f280f06 | 79ac4ee9bcbce7470867b38a084a4f3a293932815a4f873ab45e707e1f280f06
runtime/src/bounded_rolling.rs | 109d0fad6676a7d0c431b30e2c23814e622ca216866c1e1c99ed8cb86cdfd1b6 | 109d0fad6676a7d0c431b30e2c23814e622ca216866c1e1c99ed8cb86cdfd1b6
predictive-exact/src/lib.rs | 4c19619d2af6f68c37c875123a07706ea0c907e8ffaf871eb140eb11e30b393a | a04fe00316cc7dbdd7d2da10437f1ba707a1f2c54371ed4dcd753c7d6a46562a
theory/bridge/Bridge.lean | e269abb63ace6e6f5a1b3833f6792b4df0069bb230d7449fffe549c054118c85 | 411d9ada54d2669c5984bbc858e4828f7bc744e307a7f232310c332fff3fd8de
