-- Migration 055: Consult suggestions library
-- Creates a shared library of common consultation text templates
-- that doctors can pick from or type freely

CREATE TABLE consult_suggestions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  category TEXT NOT NULL CHECK (category IN ('complaint','diagnosis','advice','followup_note','examination')),
  text TEXT NOT NULL,
  specialty TEXT,  -- 'general','pediatrics','gynecology','medicine','surgery' or NULL for all
  frequency INTEGER NOT NULL DEFAULT 0,
  created_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  active INTEGER NOT NULL DEFAULT 1
);

-- Index for fast category+specialty+active+frequency sorting
CREATE INDEX idx_suggestions_category ON consult_suggestions(category, specialty, active, frequency DESC);

-- Seed common suggestions (Pakistani hospital common cases)
-- Complaints
INSERT INTO consult_suggestions (category, text, specialty) VALUES
-- General complaints
('complaint','Fever 2-3 days','general'),
('complaint','Fever with chills','general'),
('complaint','Cough 5 days','general'),
('complaint','Cough with sputum','general'),
('complaint','Body aches','general'),
('complaint','Headache','general'),
('complaint','Sore throat','general'),
('complaint','Abdominal pain','general'),
('complaint','Vomiting','general'),
('complaint','Diarrhea 2 days','general'),
('complaint','Chest pain','general'),
('complaint','Shortness of breath','general'),
('complaint','Dizziness','general'),
('complaint','Back pain','general'),
('complaint','Joint pain','general'),
('complaint','Burning micturition','general'),
('complaint','Ear pain','general'),
('complaint','Skin rash','general'),
-- Pediatric complaints
('complaint','Fever and rash','pediatrics'),
('complaint','Refusal to feed','pediatrics'),
('complaint','Loose motions','pediatrics'),
-- Gynecology complaints
('complaint','Missed period','gynecology'),
('complaint','Lower abdominal pain','gynecology'),
('complaint','Vaginal discharge','gynecology'),
('complaint','Antenatal checkup','gynecology'),

-- Diagnoses
('diagnosis','Acute Pharyngitis','general'),
('diagnosis','Viral Fever','general'),
('diagnosis','Upper Respiratory Tract Infection (URI)','general'),
('diagnosis','Acute Gastroenteritis (AGE)','general'),
('diagnosis','Urinary Tract Infection (UTI)','general'),
('diagnosis','Hypertension','general'),
('diagnosis','Type 2 Diabetes Mellitus','general'),
('diagnosis','Iron Deficiency Anemia','general'),
('diagnosis','Migraine','general'),
('diagnosis','Dengue Fever','general'),
('diagnosis','Typhoid Fever','general'),
('diagnosis','Malaria','general'),
('diagnosis','Pneumonia','general'),
('diagnosis','Asthma','general'),
('diagnosis','Peptic Ulcer Disease','general'),
('diagnosis','Acute Bronchitis','general'),
('diagnosis','Sinusitis','general'),
('diagnosis','Otitis Media','general'),
('diagnosis','Acute Tonsillitis','general'),
('diagnosis','Gastritis','general'),
('diagnosis','Acute Appendicitis','general'),
-- Pediatric diagnoses
('diagnosis','Bronchiolitis','pediatrics'),
('diagnosis','Acute Otitis Media','pediatrics'),
('diagnosis','Pediatric AGE','pediatrics'),
('diagnosis','Febrile Seizure','pediatrics'),
-- Gynecology diagnoses
('diagnosis','Normal Pregnancy','gynecology'),
('diagnosis','Threatened Abortion','gynecology'),
('diagnosis','Polycystic Ovary Syndrome (PCOS)','gynecology'),
('diagnosis','Bacterial Vaginosis','gynecology'),

-- Advice
('advice','Drink plenty of fluids','general'),
('advice','Take complete rest for 3 days','general'),
('advice','Avoid oily and spicy food','general'),
('advice','Take soft diet','general'),
('advice','Complete the full antibiotic course','general'),
('advice','Monitor temperature twice daily','general'),
('advice','Return if fever persists > 5 days','general'),
('advice','Return if breathing difficulty develops','general'),
('advice','Plenty of oral fluids (ORS if diarrhea)','general'),
('advice','Avoid smoking','general'),
('advice','Lose weight -- target 5 kg in 3 months','general'),
('advice','Check BP twice weekly','general'),
('advice','Low salt diet','general'),
('advice','Check blood sugar fasting weekly','general'),
-- Pediatric advice
('advice','Plenty of oral fluids (ORS if diarrhea)','pediatrics'),
('advice','Complete immunization schedule','pediatrics'),
-- Gynecology advice
('advice','Regular antenatal visits','gynecology'),
('advice','Iron and folic acid supplementation','gynecology'),

-- Followup notes
('followup_note','Review in 1 week with CBC','general'),
('followup_note','Review in 3 days if no improvement','general'),
('followup_note','Review in 2 weeks with reports','general'),
('followup_note','Review in 1 month','general'),
('followup_note','Return immediately if worse','general');