This is a template repository to be used as starting point for building modern web-app hosted on podman (docker) et deployed on the web ass web application and can be installed as PWA - (Evaluate a bundle as native app as a future step).
The file rust_htmx_pocketbase_template_blueprint.md describes the current state of the project.
The goal: 
UI: Evolve the project to an agentinc driven template where, from a jpeg, canva or psd design -> generate html render prototype --> Validate the prototype --> Implement the validated html in rust_htmx on the server crate to be deploy on a docker container.
Backend: Any backend update has to go through the UI process where the html prototype is updated, validated, implemented with the backend feature, tested, if any issue is detected we restart the loop.

- Update of the file structure:
Add: 
CONTEXT.md : File at the root of the project, desribes the project, the purpose of the app, and documents the Changelog after each committed change.Just provide enough introductory technical overview to give the context, keep the repo configuration be the first source of truth on the technical details and the history of the project saved in /SPEC
/SPEC : Folder holding all spec documents (plan,tickets, archived previous implementations ), DESIGN.md file describing the design rules of the project,html folder holding the html prototype to review before implementation. In this folder the progress of the project can be retraced through design documents, rules updates, technical choices and updates etc...Any new feature, go through /SPEC for analysis, planning and prototyping, before implementation.

- Development cycle and code review.
  Prototyping is done in the /SPEC/html folder.
  The rust app has two running modes, preview (dev) and prod.
  By default in dev mode the preview is rendered when in development, this is the review is humanly tested and comments are added for the next loop.
  Preview mode (compare, review, comment, iterate), a top bar appears with two buttons:
    - Prototype: This switch the view to the rendered /SPEC/html/index.html file to check the prototype alignement with the implementation.
    - Inspect: This button is opens a right side bar where any alement can selcted and a comment can be added to be used in the next loop from prototyping to implementation and review again.
  Prod mode (Ship): This is triggered by the build, and strips of the app of all features related to the review process and get the app ready for production.

Strict requirements:
- Initializing a new project, start with a visual mockup, defining the DESIGN.md through the provided DESIGN.md file in the init prompt or the default DESIGN.md of the template combined with the provided example, mockups, this step triggers and interactive questionnaire to conciliate the default DESIGN.md, the provided views, example, the project goal.
- html prototype has to be meaningfully split into re-usable components when implemented for the app, keep links between the html prototype elements (through ids structure?) and the created components in the app, so that in preview mode, when a comment is added to a component or group of components, the next agents can pinpoint the part to update in the html preview, then follows the prototype review and the trigger for implementation followed by the app review.
- Backend updates if they require modification have to go through prototyping first.
- The plan, tasks etc.. are versionned in /SPEC folder  (No github integration, the repository is the single source of truth)
- In preview mode the comment added on the components are saved in the pocketbase database in a collection exclusive to the development phase, the preview runs in the docker deployed instance, with the preview mode where comments are possible and switching to html prototoype too, comments in preview are saved in pocketbase with status, a specific skill for implementing comment changes, is triggered, through mcp or better workflow read the comments, apply the changes to the html prototype first, after review the changes are applied to the rust app, deployed, compared to html prototype, reviewed and validated. Implement a way to keep track of the iterations so status of commentsm, completion or related tasks are all in sync.

Template skills and gardrails
Add in the template skills for enforcing the contract of the development workflow.
Ex: init-app, goes through the initialization, project goal, CONTEXT.md creation, initial setup of the /SPEC folder, is project starting from a design or taking the default DESIGN.md etc...
For enforcing a project based workflow through skills, check skills from this repository, extract a compact workflow inspired by the skills, that enforce the final contract of development workflow we will apply for this template.
Skill repository: https://github.com/mattpocock/skills
