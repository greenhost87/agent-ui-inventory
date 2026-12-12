export const Profile = ({ save }: { save: () => void }) => (
  <form>
    <input placeholder="Name" />
    <button onClick={save}>Save</button>
    <a href="/help">Help</a>
  </form>
)
