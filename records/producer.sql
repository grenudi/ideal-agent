-- Who produces a data file: the project whose types write it, the item there carrying its schema, and who
-- answers for it; a refused file names them (a producer of that file is replaced).
-- --data_file string          the file's name (tables.toml), or the end of its path (oco/backlog.json)
-- --producer  string          the producer's repository, OWNER/REPO
-- --item      string?         the item in the producer's own base that carries its schema
-- --owner     string          who answers for it, and how to reach them
-- --observed  date = today    when this was read
DELETE FROM producers WHERE data_file = $data_file;
INSERT INTO producers (data_file, producer, item, owner, observed) VALUES ($data_file, $producer, $item, $owner, $observed);
