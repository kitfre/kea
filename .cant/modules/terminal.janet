(defn wait-for
  "Test a terminal: return output through a literal marker or raise the partial PTY result (reason and output)."
  [id marker]
  (def result (pty/read-until id marker :max-bytes 65536 :timeout-ms 5000))
  (if (= (get result :reason) "matched")
    (get result :output)
    (error result)))
