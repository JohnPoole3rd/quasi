(declare-const xs (Seq Int))
(assert (> (seq.len xs) 0))
(assert (not (exists (_m1 Int) (and (>= _m1 0) (< _m1 (seq.len xs)) (= (seq.nth xs _m1) 5)))))
(check-sat)
