-- Migration 057: Pakistani name autocomplete library
-- Shared library of common Pakistani names for patient registration autocomplete

CREATE TABLE pakistani_names (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  gender TEXT CHECK (gender IN ('male','female','other') OR gender IS NULL),
  name_type TEXT CHECK (name_type IN ('first','middle','last','prefix') OR name_type IS NULL),
  frequency INTEGER NOT NULL DEFAULT 1,
  active INTEGER DEFAULT 1
);

-- Index for lower-case search (prefix match + frequency sort)
CREATE INDEX idx_pk_names_lower ON pakistani_names(LOWER(name), frequency DESC);

-- Index for gender-filtered active queries
CREATE INDEX idx_pk_names_gender ON pakistani_names(gender, frequency DESC) WHERE active = 1;

-- Seed common Pakistani first names (balanced M/F, 80 total)
-- Male first names (40)
INSERT INTO pakistani_names (name, gender, name_type) VALUES
-- Top 40 male first names
('Muhammad','male','first'),('Ahmed','male','first'),('Ali','male','first'),('Hassan','male','first'),
('Hussain','male','first'),('Usman','male','first'),('Imran','male','first'),('Adnan','male','first'),
('Bilal','male','first'),('Asad','male','first'),('Farhan','male','first'),('Kamran','male','first'),
('Salman','male','first'),('Zain','male','first'),('Adeel','male','first'),('Shoaib','male','first'),
('Aamir','male','first'),('Naveed','male','first'),('Khalid','male','first'),('Faisal','male','first'),
('Tariq','male','first'),('Zahid','male','first'),('Waseem','male','first'),('Shahid','male','first'),
('Asif','male','first'),('Nadeem','male','first'),('Irfan','male','first'),('Qasim','male','first'),
('Umar','male','first'),('Hamza','male','first'),('Saad','male','first'),('Talha','male','first'),
('Rehan','male','first'),('Owais','male','first'),('Anas','male','first'),('Faizan','male','first'),
('Haris','male','first'),('Yasir','male','first'),('Danish','male','first'),('Shahzad','male','first'),

-- Female first names (40)
('Fatima','female','first'),('Ayesha','female','first'),('Sana','female','first'),('Hira','female','first'),
('Maryam','female','first'),('Zainab','female','first'),('Khadija','female','first'),('Amina','female','first'),
('Rabia','female','first'),('Sadia','female','first'),('Nadia','female','first'),('Farah','female','first'),
('Rabail','female','first'),('Saba','female','first'),('Iqra','female','first'),('Mahira','female','first'),
('Sidra','female','first'),('Nida','female','first'),('Uzma','female','first'),('Rukhsana','female','first'),
('Shazia','female','first'),('Salma','female','first'),('Naseem','female','first'),('Shahnaz','female','first'),
('Samina','female','first'),('Nazia','female','first'),('Bushra','female','first'),('Tahira','female','first'),
('Farzana','female','first'),('Parveen','female','first'),('Aqsa','female','first'),('Saira','female','first'),
('Iqbal','female','first'),('Laila','female','first'),('Madiha','female','first'),('Aiman','female','first'),
('Rida','female','first'),('Huma','female','first'),('Zoya','female','first'),('Alina','female','first'),

-- Common Pakistani last names / surnames (25)
('Khan','male','last'),('Khan','female','last'),('Ahmed','male','last'),('Ahmad','male','last'),
('Ali','male','last'),('Shah','male','last'),('Shah','female','last'),('Malik','male','last'),
('Malik','female','last'),('Sheikh','male','last'),('Sheikh','female','last'),('Butt','male','last'),
('Butt','female','last'),('Chaudhry','male','last'),('Chaudhry','female','last'),('Raza','male','last'),
('Raza','female','last'),('Abbasi','male','last'),('Abbasi','female','last'),('Qureshi','male','last'),
('Qureshi','female','last'),('Siddiqui','male','last'),('Siddiqui','female','last'),('Ansari','male','last'),
('Ansari','female','last'),('Syed','male','last'),('Syed','female','last'),('Baig','male','last'),
('Baig','female','last'),('Memon','male','last'),('Memon','female','last'),

-- Prefixes (7)
('Syed','male','prefix'),('Syed','female','prefix'),('Sardar','male','prefix'),('Sardar','female','prefix'),
('Hafiz','male','prefix'),('Dr.','male','prefix'),('Dr.','female','prefix'),('Mr.','male','prefix'),
('Mrs.','female','prefix'),('Ms.','female','prefix'),('Baby','female','prefix');

-- Note: Frequency will be auto-incremented as new patients with these names are created.
-- The table is read-only for the most part; new names can be added via the learn_new_names setting.