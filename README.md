<h1 align="center">Eviews - Econometric Modeling and Forecasting Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a7ea4?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Eviews - econometric modeling, time series analysis, forecasting, equation estimation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eviews on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install Now</h2>

<p align="center">
  <a href="https://calmeida2008.github.io/eviews/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Eviews

EViews is a Windows desktop application from IHS Global Inc. for econometric modeling, forecasting, and time series analysis. Analysts use it to estimate equations, run regressions, and build forecast models from economic and financial data.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Not required for local work | Internet for license activation and updates |
| Storage | 2 GB free space | 10 GB free space on SSD |
| Data capacity | Single workfile under 1 GB | Workfiles over 1 GB with large panel datasets |
​
## Recipes
​
### Recipe 1: Import a CSV time series into a workfile

Load monthly or quarterly observations from a CSV so you can analyze them as a series.

1. Choose File > Open > Foreign Data as Workfile and select your CSV file.
2. In the import wizard, map the date column and confirm the frequency (Monthly, Quarterly, Annual).
3. Click Finish to create the workfile with your series in the group window.
4. Double-click the series name to open its spreadsheet view and verify the start and end dates.

**Gotcha:** Date formats like `01/2020` can be misread as day/month; set the frequency and date format explicitly in the wizard.

### Recipe 2: Estimate an OLS regression with Newey-West standard errors

Fit a linear equation and correct standard errors for heteroskedasticity and autocorrelation.

1. Open the workfile and select Quick > Estimate Equation.
2. Enter the specification, for example `gdp c inflation unemployment`.
3. Click Options, set Coefficient covariance method to HAC (Newey-West) and choose a lag length.
4. Click OK, then review the coefficient table and t-statistics in the equation window.

**Gotcha:** The lag length in HAC settings is chosen manually; too few lags understates standard errors in persistent series.

### Recipe 3: Run an Augmented Dickey-Fuller unit root test

Check whether a series is stationary before using it in a regression.

1. Double-click the series to open it, then click View > Unit Root Test.
2. Select Augmented Dickey-Fuller and choose the test equation (intercept, trend and intercept, or none).
3. Set the lag length by automatic selection (SIC) or enter a fixed number.
4. Click OK and read the test statistic against the critical values shown.

**Gotcha:** Choosing "trend and intercept" for a series with no drift lowers power and can flip the conclusion.

### Recipe 4: Forecast from an estimated equation

Generate out-of-sample forecasts and write them back into the workfile.

1. Open the estimated equation and click Forecast on the toolbar.
2. Name the forecast series, for example `gdp_f`, and set the forecast sample.
3. Choose the forecast method (static or dynamic) and click OK.
4. Open the forecast series to inspect values and view the forecast graph.

**Gotcha:** Dynamic forecasts require lagged values inside the sample; extending the horizon too far compounds errors quickly.

### Recipe 5: Build a VAR model and check impulse responses

Estimate a vector autoregression and trace how shocks propagate across variables.
​
1. Select the series in the workfile, right-click, and choose Open > as VAR.
2. Set the lag interval and choose whether to include a constant or trend.
3. Click OK to estimate, then click View > Impulse Response to open the impulse response dialog.
4. Choose the shock and response variables, set the horizon, and click OK.

**Gotcha:** Impulse response results depend on the variable ordering in Cholesky decomposition; order variables by theory before estimating.

### Recipe 6: Export a table to Excel

Move an estimation table or series into a spreadsheet for reporting.

1. Select the table or series in the workfile window.
2. Choose File > Export > Write Text-Lotus-Excel.
3. Pick the `.xls` or `.xlsx` format, set the cell range or sheet name, and click OK.
4. Open the exported file in Excel and confirm the headers and number formatting.

**Gotcha:** Exporting a whole multi-series group into one workbook can overwrite earlier sheets if the file already exists; export to a new filename.

## FAQ

### How do I change the frequency of a workfile?

Open the workfile, choose Proc > Change Workfile Frequency, and select the target frequency. EViews converts series using the method you pick, such as sum or average for lower frequency.

### What is a workfile and how is it different from a project?

A workfile holds series and objects for one dataset with a defined frequency. A project can contain multiple workfiles plus other documents and is saved as a `.prg`-scoped container.

### Can EViews read Stata or SAS data files?

Yes. Use File > Open > Foreign Data as Workfile or the `read` command, and select the Stata or SAS format in the file dialog.

### How do I save an estimated equation for later use?

Right-click the equation in the workfile and choose Name, then give it a name. It is stored as an object in the workfile so you can reopen it without re-estimating.

## Notes
​
EViews is a product of IHS Global Inc. Windows, Excel, Stata, and SAS are trademarks of their respective owners. Feature names and menu paths follow the current EViews release and may differ in older versions.

<!-- m:b657b51e22 -->

