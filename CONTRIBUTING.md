<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Contribuer / Contributing

[Maintenir un champ calculé, avec exercice de régression / Maintain a computed field and reproduce a regression](docs/development.md)

## Français

Ouvrez une issue GitHub pour signaler une anomalie publique. Indiquez le commit de la branche `datasets`, le couple identifiant–version du catalogue, le chemin du fichier, la ligne ou le champ, les unités, les entrées et les deux valeurs comparées. Citez la page ou la table de référence et sa révision. Si un autre cas avec les mêmes conventions concorde, joignez-le. Gardez les données confidentielles hors de l’issue.

Pour une correction de génération, ciblez la branche `datasets` dans votre proposition et modifiez le générateur sous `src/`. Si l’erreur est dans l’opération appelée via le hub, proposez la correction dans la branche du moteur et indiquez sa révision dans le signalement. Documentez les conditions de mesure et l’incertitude avant de changer une tolérance. Une correction manuelle du CSV disparaîtrait à la prochaine génération.

Rejouez les [contrôles locaux](docs/audit.md) et joignez leur résultat. Rayan approuve les modifications et la publication officielles. La [licence](LICENSE) définit la référence de provenance à conserver pour votre copie ou votre dérivé.

## English

Open a GitHub issue for a public discrepancy. Include the `datasets` commit, catalogue ID and version, file path, row or field, units, inputs and both values. Cite the source page or table and its revision. Include a passing case under the same conventions if available. Keep confidential material out of the issue.

For a generation defect, target the `datasets` branch and change the generator under `src/`. For a defect in an operation called through the hub, propose the fix on the engine branch and identify its revision in the issue. Document measurement conditions and uncertainty before changing a tolerance. A hand-edited CSV would be overwritten on regeneration.

Run the [local checks](docs/audit.md) and include the results. Rayan approves official changes and publication. The [license](LICENSE) specifies the provenance reference to retain with your copy or derivative.
