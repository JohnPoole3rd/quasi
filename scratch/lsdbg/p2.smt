(declare-const xs (Seq Int))
(assert (not (= (seq.len (seq.++ (seq.extract xs 0 0) (seq.++ (seq.unit 5) (seq.extract xs 1 (seq.len xs))))) (+ (seq.len xs) 1))))
(check-sat)
