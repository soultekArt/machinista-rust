Test feature for demo:
Update the demon main page app to add:
- The purpose of the demo, is a website for introducing a music band and it universe and releases.
- A hero page with centered title: Soultek , subtitle: Le voyage de Soulcito.
- Under the title a card with a tarot card, when clicked this card opens up a youtube video and start playing: For an example check the main page of the website: soultek.art, retrieve the fonts used, the content and the color scheme, for the look and feel use the design in the path: designs/Soultek-Landing-Page.svg, only implement the home-page for now.
- Update the inspect view so that any dynamic content field can be edited from the inspect, for example, changing the background image, the text content.
- Add a new path /manage: This page brings to an administration page protect by login and password, on this page. Each page of the app has a form where the content can be updated. The goal of this page is to allow dynamic content update, using the same process used by the inspect when in the development phase.
- When the the design-faste-frontend is triggered, if any external assets are loaded, move them to static folder, static content is overriden by content from pocketbase when this is update through inspect or when the app is live and it's updated by uploading a new file.
