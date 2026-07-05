# Zombie Distribution Plot Script

This folder contains a small Python script to draw a graph from zombie distribution data.

## Input format

CSV with one of these formats:

1. `zombies,probability`
2. `zombies,count` (probability is computed automatically)

## Install dependency

```powershell
python -m pip install -r scripts/requirements.txt
```

## Run

```powershell
python scripts/plot_zombie_distribution.py scripts/sample_distribution.csv -o scripts/sample_distribution.png
```

## Custom title

```powershell
python scripts/plot_zombie_distribution.py scripts/sample_distribution.csv --title "Day 31 distribution"
```

