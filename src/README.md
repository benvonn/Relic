# Relic: A git clone
Relic is a git clone made with my homelab and learning/practicing Rust in mind. I was aiming to have version control even without github, so it will push and store into my servers.

## Commands
The commands will be translated to the corresponding Git Command.

`relic [cmd]`

| Relic Cmd | Translation | Notes |
| ----------| ----------- | -------|
|   sync    |  init   | similar to git, please make sure you "sync" in home directory. Or your device will steal your lunch money and kick you the ears|
|   add     |  add    | self explanatory, this will add files listed, or you can use "." to add all/new changes|
|   comp    | commit  | Creates a commit or log of the added changes to be pushed to the repo. Just because you inject doesn't mean that's it|
|  inject   |  push   | pushes commit to repo, this means that's it|






### Core List
- [x] blob creation
    - [ ] blob saving 
    - [ ] blob loading
- [ ] Tree creation
- [ ] Commit creation
### Commands Completed
- [x] relic sync
- [ ] relic add
- [ ] relic comp
- [ ] relic inject
### Other
- [ ] Changes visualizer
