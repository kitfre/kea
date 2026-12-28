# Review before copying to ~/.config/kea/hooks.janet. This replaces
# the built-ins. Space starts watching only the folder selected in Projects.
# For a trusted Cargo folder, replace :check-on-save below with these two
# rules to write files on save. Use exact IDs from project.actions. The
# built-in Format toggle does not control custom rules.
# (hooks/on :project/changed :format-on-save (fn [e] [:run :cargo.format]))
# (hooks/on :format/finished :after-format
#   (fn [{:status status}]
#     (if (= status :passed) [:run :cargo.check] [:notify "Format failed"])))

(def tell-me-when-green
  (fn [name]
    (fn [{:tests tests}]
      (if (= :passed (get tests name))
        [:notify "Receipt eviction regression passed!"]))))

[(hooks/on :project/changed :check-on-save
   (fn [{:paths paths}]
     (if (some (fn [p] (string/has-suffix? ".blood" p)) paths)
       [:run :blood.check])))

 (hooks/on :check/finished :check-result
   (fn [{:project project :status status}]
     (if (= status :passed)
       # Test executes checkout code. Remove this branch to just check.
       (if (= project "kea") [:run :blood.test])
       [:notify (string project ": Check " status)])))

 (hooks/once :test/finished :regression
   (tell-me-when-green
     "kea.receipt eviction never uncovers the original Build plan or a late inspection"))

 (hooks/on :usage/changed :low-quota
   (fn [{:provider provider :remaining remaining}]
     (if (< remaining 10)
       [:notify (string provider " has " remaining "% remaining")])))]