<h1 align="center">Isee Stella Architect - System Dynamics Modeling Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-4c9a2a?style=flat" alt="Version 2026"></p>

<p align="center"><i>Isee Stella Architect - system dynamics, stock and flow modeling, agent-based simulation, Windows modeling tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Isee Stella Architect on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://bit-node-bear.github.io/isee-stella-architect/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Isee Stella Architect

Isee Stella Architect is a system dynamics and agent-based modeling environment published by isee systems. It lets analysts build stock and flow diagrams, connect them to behavioral equations, and run simulations to explore how policy and feedback structures shape outcomes over time.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable display adapter | Dedicated GPU for large interface rendering |
| Storage | 500 MB free disk space | 1 GB free for models and simulation output |
| Product | Active license or trial activation | Interface Builder module for interactive dashboards |

## Recipes

### Recipe 1: Build a stock and flow from a blank model

Start a new diagram and lay down the core structure of a simple inventory system.

1. Open **File > New** and pick the Blank Model template.
2. Drag a **Stock** tool onto the canvas and double-click it to name it Inventory.
3. Add a **Flow** from the cloud into the stock and name it Production.
4. Drag a second Flow from the stock outward and name it Shipments.
5. Open the equation panel on each flow and enter the rate expressions.

**Gotcha:** A flow that draws from a stock must attach to the stock boundary, not float on the canvas, or Stella reports an unconnected flow error at run time.

### Recipe 2: Add a connector and converter for feedback

Wire a variable into a flow equation so the model responds to feedback.

1. Drag a **Converter** onto the canvas and name it Desired Inventory.
2. Select the **Connector** tool and draw from the converter to the Production flow.
3. Double-click the Production flow to open its equation.
4. Reference the converter name in the equation, for example (Desired Inventory - Inventory) / Adjust Time.
5. Click **Check Model** in the toolbar to verify the connectors resolve.

**Gotcha:** Connectors only pass information, not material. A connector into a stock is ignored unless the stock has an equation that actually uses the value.

### Recipe 3: Run a simulation and read the results graph

Execute the model and capture a behavior-over-time plot.

1. Press **Run** on the toolbar or use the Simulation menu to start the run.
2. Open the **Results** tab to see the default behavior-over-time graph.
3. Click a variable in the graph legend to toggle its series on or off.
4. Use **File > Export** in the graph to save a CSV of the run data.

**Gotcha:** If the run button is disabled, an equation still has an unresolved error, so run Check Model before assuming the simulation settings are wrong.
​
### Recipe 4: Create an interface with a slider and graph

Give the model a dashboard so users can adjust an input without editing equations.

1. Switch to the **Interface** layer using the panel at the bottom of the window.
2. Drag an **Input slider** onto the interface and bind it to Desired Inventory.
3. Drag a **Graph** onto the interface and bind it to Inventory and Shipments.
4. Set slider minimum and maximum in the properties panel, then press **Run**.
5. Save with **File > Save As** as an .stmx model file.

**Gotcha:** Interface sliders only change a value if the bound variable is a plain converter; binding to a stock or flow equation will not let the slider override it.

### Recipe 5: Add agent-based logic to an existing model

Extend a stock and flow model with individual agents that carry state.

1. Enable the agent-based layer from the **Model** menu and confirm the extension is listed.
2. Add an **Agent** primitive and define its attributes in the properties panel.
3. Assign agents to a population stock so counts stay consistent with the flow model.
4. Reference agent attributes inside an existing flow equation to drive rates from individual behavior.
5. Run the model and compare the aggregate plot against the pre-agent version.

**Gotcha:** Agent populations and stock arrays share namespace, so reuse an identical name for an agent attribute and a stock and Stella will flag a duplicate identifier.
​
### Recipe 6: Publish a model for non-modelers

Package the model so a colleague can run it without seeing the diagram.

1. Open **File > Publish** or the interface publishing option in the menu.
2. Choose to hide the model layer and expose only the interface you built.
3. Set a password or license note if the recipient should not edit equations.
4. Save the published file and test it by opening the .stmx on a clean machine.

**Gotcha:** A published model that references external data files will break if those files are not shipped alongside it, so bundle inputs in the same folder.

## FAQ

### How do stock and flow equations differ from converter equations in Stella Architect?

A stock equation integrates over time and only needs an initial value, while a flow and a converter both compute instantaneously from other variables. Mixing the two up produces unit or integration errors when the model runs.

### Can Stella Architect import data from Excel to drive a model?

Yes. Add a data input variable, point it at an .xlsx or .csv file through the input dialog, and Stella reads the column or range you specify for each run. Ensure the file path is relative if the model will move between machines.

### What does the Interface Builder change about a model?

It adds a separate presentation layer with sliders, graphs, and buttons bound to model variables, so readers can interact with the simulation without touching the diagram or equations.
​
### How do I keep simulation results reproducible across machines?

Fix the time step, start and end times in the run settings, and avoid time-dependent random functions unless you seed them. Save those run settings with the model so every copy starts from the same configuration.

## Notes

Isee Stella Architect and Stella are products of isee systems, Inc. Windows is a trademark of Microsoft Corporation. Model files use the .stmx extension and are owned by their authors. Requirements reflect the current release and may change in future versions.

<!-- m:6fe49a117e -->

